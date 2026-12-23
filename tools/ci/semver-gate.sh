#!/usr/bin/env bash
# Fail a pull request that breaks a stable surface without announcing it
# (S2): the Rust API, the viewer's wasm bindings and the CLIs' JSON.
# For the Rust API two checks, because neither alone sees every break:
#
# - cargo-semver-checks lints the API against the base. Exit 100 is a
#   verdict (violations found), 101 a check that could not complete.
#   While the baseline is before 1.0 the release type is `patch`, so
#   anything not patch-compatible counts; from 1.0 it is `minor`, so a
#   change that only needs a minor release (adding `#[must_use]`, say)
#   does not. Additive breaks, such as a variant added to an exhaustive
#   enum, are this check's: the listing diff below sees only removals.
# - cargo-public-api lists every public item with its full signature, at
#   the base and at the head. A base line missing from the head is an item
#   removed or changed, which covers what cargo-semver-checks documents it
#   misses, such as a parameter's type. An added line is not breaking.
#   Paired changes to a type's Freeze implementation are reported separately.
#
# A breaking change passes only when the pull request's title carries the
# Conventional Commits `!` or its body a `BREAKING CHANGE:` footer, read
# from the API so that re-running the job after a retitle sees it. A tool
# that cannot complete fails the job whatever the title says.
#
# Runs on the pull request's merge commit, as actions/checkout checks it
# out, and needs PR, REPO and GH_TOKEN, cargo-semver-checks and
# cargo-public-api, and the nightly named by PUBLIC_API_TOOLCHAIN.
#
# Run with --listings BASE HEAD to compare existing listings in isolation.
# Exit 100 means a removed or changed item, 0 means no break was found.
set -uo pipefail

# grep, with "selected nothing" (status 1) told apart from "could not run"
# (2 and up), which ends the job: a comparison that failed must never read
# as no difference.
pick() {
    grep "$@"
    case $? in
        0|1) return 0 ;;
        *)
            # To stderr: stdout is the list being written.
            echo "::error::grep $* could not run" >&2
            exit 1
            ;;
    esac
}

# The impl line of `core::marker::Freeze` for one type, either way round
# (`impl Freeze for T`, `impl !Freeze for T`, with or without generics). It
# is anchored on the impl's own trait, so a line that only mentions Freeze
# (a bound in another impl's `where`, an item of that name) is not one.
# Such a line is set aside only where the same type has one on each side
# of the comparison: the type is in both listings and its Freeze impl
# changed. A type the head adds or removes keeps its Freeze line with its
# other lines.
#
# Stable Rust callers cannot name or require Freeze. A private OnceLock
# can change it without changing any stable trait. Keep checking Send,
# Sync, Unpin, UnwindSafe and RefUnwindSafe as before.
#
# Losing Freeze can still prevent a shared borrow of a const fn result
# in a const or static initializer (E0492). Check the reported types for
# public const constructors and constants, including wrappers that hold
# the type by value.
freeze_impl='^impl(<.*>)? !?core::marker::Freeze for '

# Compare two cargo-public-api listings, the base's and the head's: status
# 100 when the head removed or changed a public item of the base, 0 when it
# did not. Leaves removed-api.txt (what fails), added-api.txt (reported) and
# freeze-api.txt (reported) in the current directory.
compare_listings() {
    local base=$1 head=$2 verdict=0 added output
    # Check both inputs before opening any output. Compare file identities
    # so relative paths, symlinks and hard links are covered too.
    if [[ ! -f "$base" || ! -f "$head" ]]; then
        echo "::error::expected two API listing files" >&2
        return 2
    fi
    for output in removed-api.txt added-api.txt freeze-api.txt base-only-api.txt head-only-api.txt; do
        if [[ "$base" -ef "$output" || "$head" -ef "$output" ]]; then
            echo "::error::an API listing is also an output file ($output)" >&2
            return 2
        fi
    done
    for output in removed-api.txt added-api.txt freeze-api.txt; do
        : > "$output" || exit 1
    done
    pick -vxF -f "$head" "$base" > base-only-api.txt || exit 1
    pick -vxF -f "$base" "$head" > head-only-api.txt || exit 1
    # First index the changed Freeze impls by file and type. Then emit the
    # two differences in listing order, separating only matching pairs.
    awk -v pattern="$freeze_impl" -v base=base-only-api.txt -v head=head-only-api.txt '
        function self_type(line) {
            sub(pattern, "", line)
            sub(/ where .*$/, "", line)
            return line
        }
        !emit {
            if ($0 ~ pattern) seen[FILENAME, self_type($0)] = 1
            next
        }
        {
            other = FILENAME == base ? head : base
            if ($0 ~ pattern && ((other, self_type($0)) in seen)) {
                print > "freeze-api.txt"
            } else if (FILENAME == base) {
                print > "removed-api.txt"
            } else {
                print > "added-api.txt"
            }
        }
    ' base-only-api.txt head-only-api.txt emit=1 base-only-api.txt head-only-api.txt || {
        echo "::error::the API listings' differences could not be sorted"
        exit 1
    }
    rm -f base-only-api.txt head-only-api.txt
    if [ -s removed-api.txt ]; then
        echo "Public items at the base that the head removed or changed:"
        cat removed-api.txt
        verdict=100
    fi
    # Additions are reported so authors can check their intended visibility.
    if [ -s added-api.txt ]; then
        added=$(grep -c '' added-api.txt)
        echo "Public items the head adds ($added):"
        cat added-api.txt
        echo "::notice::This change adds $added public item(s) to the stable rvt-open API; the semver checks job's log and summary list them."
        if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
            {
                echo "### Public items this change adds to the stable rvt-open API ($added)"
                echo
                echo "Not breaking, but kept through 1.x once released: check each is meant to be public."
                echo
                echo '```'
                head -n 200 added-api.txt
                [ "$added" -gt 200 ] && echo "... and $((added - 200)) more (the job log has them all)"
                echo '```'
            } >> "$GITHUB_STEP_SUMMARY"
        fi
    fi
    if [ -s freeze-api.txt ]; then
        echo "Freeze impl lines that changed for a type in both listings (reported, never failed):"
        cat freeze-api.txt
        echo "::notice::This change alters core::marker::Freeze for a public type (the semver checks job's log has the lines). It is not counted as breaking; tools/ci/semver-gate.sh says what it can still break."
    fi
    return "$verdict"
}

if [ "${1:-}" = --listings ]; then
    [ $# -eq 3 ] || { echo "usage: $0 --listings BASE HEAD" >&2; exit 2; }
    compare_listings "$2" "$3"
    exit $?
fi

# The base is the merge commit's first parent: main as GitHub merged the
# pull request into it. The event's base.sha can be older than
# main at merge time, and comparing with it counts changes main
# took since as the pull request's.
BASE=$(git rev-parse HEAD^1) || exit 1

# The policy follows the baseline's version, not the head's: the pull
# request that takes the crate to 1.0 is still judged by pre-1.0 rules.
version=$(git show "$BASE:Cargo.toml" \
    | python3 -c 'import sys, tomllib; print(tomllib.loads(sys.stdin.read())["package"]["version"])')
case "$version" in
    0.*) release_type="patch" ;;
    *) release_type="minor" ;;
esac
echo "baseline rvt-open $version: cargo-semver-checks at release type $release_type"

breaking=0
cargo semver-checks -p rvt-open --baseline-rev "$BASE" --default-features --release-type "$release_type"
case $? in
    0) ;;
    100) breaking=1 ;;
    *)
        echo "::error::cargo-semver-checks could not complete; see the log above"
        exit 1
        ;;
esac

cargo public-api --help || exit 1
listing() {
    (cd "$1" && cargo +"$PUBLIC_API_TOOLCHAIN" public-api -p rvt-open) > "$2" \
        || { echo "::error::cargo public-api could not list the API at $1"; exit 1; }
}
base_dir="${RUNNER_TEMP:-/tmp}/semver-base"
git worktree add --detach "$base_dir" "$BASE" > /dev/null || exit 1
listing "$base_dir" base-api.txt
listing . head-api.txt
git worktree remove --force "$base_dir"
echo "public API: $(wc -l < base-api.txt) items at the base, $(wc -l < head-api.txt) at the head"
compare_listings base-api.txt head-api.txt
case $? in
    0) ;;
    100) breaking=1 ;;
    *)
        echo "::error::the API listings could not be compared"
        exit 1
        ;;
esac

# The other stable surfaces (RELEASE.md, "What 1.0 keeps stable"), each
# against the base's: the wasm bindings the viewer calls, the Python
# package's type stubs (which CI's stubtest holds to the built wheel), and
# the JSON the CLIs and the Python package print. Exit 100 is a verdict,
# anything else a check that could not run.
surface() {
    "$@"
    case $? in
        0) ;;
        100) breaking=1 ;;
        *)
            echo "::error::$* could not run"
            exit 1
            ;;
    esac
}
work="${RUNNER_TEMP:-/tmp}/semver-surfaces"
mkdir -p "$work/base"
git show "$BASE:rvt-wasm/src/lib.rs" > "$work/base-wasm.rs" || exit 1
base_stubs() { git show "$BASE:python/$1/__init__.pyi"; }
{ base_stubs rvt_open 2>/dev/null || base_stubs rvt; } > "$work/base-stubs.pyi" || exit 1
git archive "$BASE" docs/schemas | tar -x -C "$work/base" || exit 1
surface python3 tools/ci/wasm-api.py compat "$work/base-wasm.rs" rvt-wasm/src/lib.rs
surface python3 tools/ci/python-api-compat.py "$work/base-stubs.pyi" python/rvt_open/__init__.pyi
surface python3 tools/ci/schema-compat.py "$work/base/docs/schemas" docs/schemas

if [ "$breaking" -eq 0 ]; then
    echo "The stable surfaces have no breaking change against the base."
    exit 0
fi
title=$(gh api "repos/$REPO/pulls/$PR" --jq .title)
body=$(gh api "repos/$REPO/pulls/$PR" --jq '.body // ""')
if grep -qE '^[a-z]+(\([^)]*\))?!:' <<< "$title" \
    || grep -qE '^BREAKING[ -]CHANGE:' <<< "$body"; then
    echo "::notice::A stable surface has a breaking change (above), and the pull request announces it."
    exit 0
fi
echo "::error::A stable surface has a breaking change (above) that the pull request does not announce. Mark the title type(scope)!: or undo the change, then re-run this job."
exit 1
