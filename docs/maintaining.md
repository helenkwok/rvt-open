# Maintaining rvt-open

How this repository is run, so contributors know what to expect and
maintainers do the same thing each time. The rules for contributors are in
[`CONTRIBUTING.md`](../CONTRIBUTING.md); the release procedure is in
[`RELEASE.md`](../RELEASE.md).

## Triage

Every issue and pull request gets a reply that says what happens next. There is
one maintainer and no response-time guarantee, but nothing is left without an
answer. New issues arrive from the issue forms with `needs-triage`.

1. Questions go to Discussions,
   with a link. An issue that duplicates another is closed with a link to it.
2. Every open issue carries a `type:*` and a `priority:*` label, and an `area:*`
   label unless its type is `type:ci`, `type:docs`, `type:release` or
   `type:project-management`. `needs-triage` comes off when they are set.
3. An issue with a user-facing acceptance criterion (an element, a property, a
   geometry residual against Revit's own export) goes into the milestone it
   serves. Format research with no such criterion stays open and unscheduled, so
   it neither blocks a release nor inflates one.
4. An issue is closed when its acceptance criteria are met, with the evidence
   linked, or when it is superseded, with the superseding issue linked. It is
   never closed for being old.

### Labels

| Label | Meaning |
|---|---|
| `type:bug` | Something rvt-open gets wrong: a wrong value, a crash, a regression. |
| `type:feature` | Something rvt-open cannot do yet. |
| `type:research` | Work on the file format, or a measurement with no change to the output yet. A new on-disk finding is research too. |
| `type:docs` | Documentation and guidance for users. |
| `type:test` | Tests, fixtures, corpora and validation. |
| `type:ci` | CI, workflows, repository automation and settings. |
| `type:release` | Packaging a release, its provenance, and checking what ships. |
| `type:security` | Security, the supply chain, privacy and network safety. |
| `type:project-management` | Planning, triage and how contributions are handled. |
| `area:*` | The part of the code it touches: `elements`, `partitions`, `geometry`, `ifc`, `reader`, `writer`, `walker`, `python`, `cli`, `viewer`, `corpus`, `product`. Work on the repository rather than the code (`type:ci`, `type:docs`, `type:release`, `type:project-management`) needs none. |
| `priority:P0` to `priority:P3` | P0 is reserved for immediate release or security impact. P1 is work the beta path needs, P2 quality and hardening, P3 follow-up after the core milestones. Format research with no user-facing criterion stays unscheduled (rule 3). |
| `good first issue`, `help wanted` | Small, self-contained tasks for newcomers, and work where outside help is wanted. |
| `needs-triage` | Not yet triaged; the issue forms set it. |
| `community` | A pull request or issue from outside the maintainers. |
| `needs-split` | Too large to review whole; to be split into per-capability pull requests. |
| `dependencies` with an ecosystem label | Dependabot's pull requests. |

An issue closed without work says why in its closing comment, closed as "not
planned" or "duplicate" with a link.

### Milestones

A milestone is a release line. It is closed when its release ships, and the
issues still open move to the next milestone that serves them. The plan is the
milestones and the issues under them; [`ROADMAP.md`](../ROADMAP.md) describes them and are updated
when a release ships.

## Pull requests

- A pull request is required for everyone, and nobody can bypass the ruleset,
  the maintainer included. An emergency change goes through a pull request like any other,
  or the ruleset is edited deliberately and the edit committed.
  Merges are **squash only**, commits must be **signed**, history is linear, and
  the branch must be up to date with `main`. The one required check is
  `CI passed`, CI's summary job, which passes only when every CI job (macOS
  and Windows, corpus tier 2, IfcOpenShell validation,
  wheels and the audits included) passed or was skipped, so auto-merge waits
  for all of them. A draft runs only the fast jobs; marking it ready runs
  the full set. Measure and the release and deploy workflows are not part
  of it.
- The squash commit's title is the pull request's title plus its number and its
  body is the pull request's description, so the description is permanent
  history: fix it before merging.
- A first-time contributor's workflow runs wait for a maintainer to approve them
  (the repository's policy for outside pull requests is "require approval for
  first-time contributors"; the "Approve and run" button, or
  `gh api -X POST repos/helenkwok/rvt-open/actions/runs/<run-id>/approve`).
  Read the diff first, `.github/`, build scripts and anything that runs at build
  or test time above all. Approving a run lets the pull request's checks run with
  a read-only token and no secrets; it grants no write or merge access. Held
  runs and contributions left without a reply for more than two days are
  flagged to the maintainer, because a run nobody approves gives the
  contributor no feedback at all.
- A contributor's work is credited. The squash commit's author is the pull
  request's author. A contributor's unsigned commits cannot land, since `main`
  requires signed commits, so the maintainer replaces them on the contributor's
  branch with the same change, signed as committer, keeping the contributor as
  author, checks that the change set is identical, and says so on the pull
  request. Where the squash keeps no commit of a contributor's, its message
  credits them by name and email.
- A very large pull request is reviewed against measurements, labelled
  `needs-split`, and the parts that hold up are merged as their own pull
  requests.
- Every measured claim in a pull request links the run or command that
  produced it, and what is not established is stated. `docs/status.md`, the
  support matrix, the README and a changelog fragment
  ([`changelog.d/`](../changelog.d/README.md)) change in the same pull request
  as the capability they describe.

## Measure's score cache

Measure runs about 40 scorers and four schema checks on every model, and most
pull requests move the export of only a few of them. A step whose inputs are as
they were in an earlier run takes that run's output from the score cache
(`tools/ci/measure-cache.py`) instead of running; exports, `rvt-info`,
`rvt-gltf`, the witness exports, diagnostics and probes always run. A hit
writes the cached output and a `<step> cached` line to the model's
`timings.log`; every output is the one a run would have written.

- **Key.** The sha256 of the step's name and arguments; the content of every
  file argument (the rvt-open IFC without its `FILE_NAME` and `IFCOWNERHISTORY`
  lines, which carry the export time, so a rebuild that writes the same model
  hits; Revit's export; the glTF; the validation findings); the scorer and
  every module of `tools/re` and `tools/ci` it reaches by import, importlib
  path or name, and every file of `tools/re` and `tools/ci` that is not Python
  (the Measure script, the requirements, the schemas); the value of every
  environment variable the scorers read (apart from the two that size the mesh
  cache), which is `PSETS_MISSING` for `psets_vs_ifc` and `qtos_vs_ifc`; the
  files a scorer reads that its arguments do not name (`qtos_vs_ifc`'s
  `diagnostics.json`, `unfilled_openings_vs_ifc`'s sibling Revit exports); the
  Python minor version (not the patch: a runner image moves it, 3.12.15 to
  3.12.16 in a run, which cost two of six shards every hit), the
  platform, the sha256 of `tools/ci/requirements-ifc.txt`, the installed
  version of every package it pins, the versions IfcOpenShell and numpy
  report, `RVT_IFC_FLAGS`, and the sha256 of `measure-cache.py` itself, so a
  change to what is kept or looked up starts a cache. Each entry therefore
  hashes the rvt-open IFC, Revit's reference IFC (or the glTF), the command-line
  arguments, the scorer and its transitive `tools/re` and `tools/ci` imports,
  the environment variables they read and the library versions.
- **What is never cached.** A step whose closure lists or walks a directory,
  takes a directory from an argument, opens a file by a literal path, runs a
  program, draws a number or a date, reads the IFC's export time or reads an
  environment variable by a computed name, or one given a directory as an
  argument: the cache tells the reason in `score-cache-<shard>.log` and runs
  it. A new scorer that reads anything but the files it is given is run every
  time until `EXTRA_INPUTS` in `measure-cache.py` names what it reads. A step
  is kept only if it finished with status 0 and neither its output nor any file
  it also wrote (the validation findings, the rules summary) is over 4 MiB or
  shows a failure a rerun could mend (`unreadable:`, a traceback, a
  `MemoryError`, a dead worker); `ifc_validate_summary.py --both` exits 1 when
  a check failed, where its separate runs print the failure and exit 0. An
  entry that lacks a file the step wrote is a miss.
  The held-out models, BIMcollab's and the pairs that were held out
  (`holdout-*`, `bimcollab-*`, `spent-*`: BIM Whale's AdvancedProject was spent
  and held out again on 2026-11-03), of which only counts leave the runner
  (`tools/ci/scrub-holdout-results.sh`), are never looked up or stored, because
  the Actions cache of a public repository can be restored by a workflow that a
  fork's pull request changes: nothing the scrub removes may be in it, and a
  pair's results do not become safe by being spent. Each entry names its model,
  and the end of every run removes any entry that names one of those models or
  none and prints the entries by model prefix, so the saved cache is shown to
  hold none. That gives up caching a share of the work, not a small one: in
  the unfiltered a run the 18 held-out models took 32.8 of the 119
  task-minutes of model steps (28%); they run only with `-f holdout=true`.
- **Where it lives.** Each shard of the run, whatever it is called, restores
  the newest `measure-scores-v2-main-<shard>.*` cache after the measured code
  has built (a build script never sees a writable cache) (a run given `models`
  is the shard `all`, with a cache of its own,
  built by earlier runs of that kind). It is saved only where rust-cache is saved: the
  workflow dispatched from `main` and the side measuring `main`'s own code
  (`inputs.ref` empty, or `base` `main`), because the build scripts of any
  other ref run on the runner and must not write what a later `main` run
  reads. A pull request run, and a run of any other ref, only reads. Keying on
  the scorers makes an entry reachable only by a run whose scorers, files and
  libraries hash alike, but that is not safe by construction: a build script of
  the measured ref could rewrite the installed IfcOpenShell, which the key
  names only by version, and the cache would then hold what that run produced.
  That is why only `main`'s own code saves it. A run dispatched with `-f
  score_cache=<name>` reads and saves a cache of its own,
  `measure-scores-v2-x-<name>-<shard>.*`, from any ref (GitHub scopes a
  branch's caches to that branch, and the shared cache never reads the name);
  this is how a change to the cache itself is proved. `-f score_cache=off`
  runs every step as before.
- **Bounds.** Entries not used for 21 days are removed, then the oldest past
  256 MiB; a run saves a new cache only if it kept an entry, pruned one or
  refreshed one unused for three days, and
  `tools/maintainer/clean_caches.py` deletes the generations a newer one
  supersedes. An entry is a scorer's text output (kilobytes), so the cache is
  a few MiB, not GiB. `results/score-cache-<shard>.log` in the artifact lists every
  hit, miss, kept and uncached step with the first twelve characters of its key.
- **Checking it.** The run after a change to an export is the check that the
  key follows the IFC: its changed models miss and the rest hit. To check a
  change to the cache or to a scorer, run Measure twice on one branch with
  `-f score_cache=<name>` (cold, then warm) and once with `-f
  score_cache=off`, and `diff -r` the three results apart from `*.log`,
  `commit.txt` and `runner*.txt` (`diagnostics.json` is not left out: it is
  byte-identical across runs of one commit, and `qtos_vs_ifc` reads it); to
  check that a changed input misses, run the same name at two commits whose
  exports differ for some model, and the second must miss on the models that
  moved and hit on the rest, and diff clean against a run with the cache off
  at that commit; a warm run with `-f
  psets_missing=Pset_WallCommon.Reference` must miss `psets_vs_ifc` on every
  model and hit everything else.

Measure also keeps the three binaries its Build step makes (`rvt-ifc`,
`rvt-gltf`, `rvt-info`) under `rvt-bin-v1-<full SHA>-<OS>-<arch>-<toolchain
hash>-ci`, so the shards of a run, and every run that measures `main`'s commit
as its base, build them once (the build is about 70 seconds of each job). What
the cache holds is a function of its key, the code of that commit built by that
toolchain, and only a run of that commit restores it, so a run of any ref may
save it (a pull request's run does not: its caches are its own). A ref that is
not a full SHA is built each time, the probe examples always are, and
`clean_caches.py` keeps the newest sixteen.

## Projected graphs

A native pass that reads a few fields of a large graph can decode it projected
(`native_parameters::decode_graph_projected`, `native_document::Options::graph_fields`):
every byte is read and checked as in the full decode, so the record is refused for
the same reasons, but only the listed fields are built. Each list is a `pub const`
beside the one function that reads the projected graph
(`Registry::ingest_binding_context`, `native_walls::wall_facts`,
`native_es_catalog::from_graph`), and a field that function comes to read must be
added to its list, because a field left out reads as absent without an error.

## Dependencies and the MSRV

`rust-version` in `Cargo.toml` is the oldest stable Rust the crate builds on, and
the MSRV job in CI checks every target (`cargo check --all-targets`) on exactly that release. It is one of the jobs
`CI passed` requires, named `build + real files / ubuntu-24.04 / msrv` so that
the name does not change when the release does. The MSRV is never lower than the
floor the 2024 edition sets (1.85), and it moves up when a dependency worth
taking needs a newer compiler: quick-xml 0.42 needs 1.86 and earcut 0.4.10 and
later call `is_multiple_of`, which is stable from 1.87; rusqlite 0.41 (the
`sqlite` feature) needs 1.89, so the MSRV is 1.89. It
is raised in a minor release, never in a patch, and the CHANGELOG says so.

A Dependabot pull request that fails the MSRV job cannot merge as it is. Either
the MSRV is raised in the same pull request, with the reason and the crates it
unblocks in the description, or the update is held with a comment in
`Cargo.toml` naming the release it needs. earcut declares no `rust-version`, so
Cargo's MSRV-aware resolver cannot warn about it: the MSRV job is the only check.
Raising the MSRV also brings the lints that need it (at 1.87, clippy's
`manual_is_multiple_of`), which the same pull request fixes.

A dependency of a parser (quick-xml, flate2, encoding_rs, cfb) is measured, not
only built. Run Measure with `-f families=true` (see
[`CONTRIBUTING.md`](../CONTRIBUTING.md)): it diffs `rvt-info`'s output on the six
reference models and the eleven Autodesk families, which is the only place the
PartAtom reader is measured, since the IFC export never reaches it. For the
PartAtom reader, dispatch `fuzz.yml` on the branch as well
(`-f target=fuzz_part_atom -f duration_seconds=300`), and cite both runs in the
pull request.

## Releases

Tags `v*` are protected by the `release-tags` ruleset: only a maintainer can
create one, and none can be moved or deleted. Pushing a tag runs
`.github/workflows/release.yml`, which builds the CLI archives and the
WebAssembly package and publishes them on the GitHub release with
build-provenance attestations ([`RELEASE.md`](../RELEASE.md)). Each release is
described in the release notes and the CHANGELOG.

## Security and automation settings

Configured on the repository:

- Private vulnerability reporting, secret scanning with push protection,
  Dependabot alerts and security updates are on. Dependabot opens weekly version
  updates for Cargo (the crate, the fuzz workspace and `tools/ci/witness-ifc-lite`),
  GitHub Actions (the workflows and the composite actions under
  `.github/actions`), the viewer's npm packages, the Python packages CI pins in
  `tools/ci/requirements-*.txt` and the Codespaces notebooks pin in
  `.devcontainer/requirements-jupyter.txt`, the base images of
  `docker/Dockerfile` and `.devcontainer/Dockerfile`, and the Dev Container
  Features `.devcontainer/devcontainer.json` installs, with minor and patch
  updates grouped; major updates arrive one at a time and are migrated by hand
  when they need it. A release
  waits three days (seven for a major Cargo or npm one) before it is proposed, and commit
  titles read `build(deps): ...`. The witness's `ifc-lite-core` is never
  proposed: it is pinned to an exact version on purpose, as a different version
  is a different witness.
- CodeQL (`.github/workflows/codeql.yml`) analyses the workflows, the
  viewer's TypeScript and JavaScript, the Python bindings and the Rust crate,
  on every pull request, push to main and weekly. The default setup stays
  off: it cannot scan Rust, and GitHub refuses an advanced setup's results
  while it is on.
- Every action is pinned to a full commit SHA and the repository requires it.
  The default workflow token is read-only.
- Deleting or force-pushing `main` is blocked.
- The repository stores
  no Actions secrets.

## Housekeeping

At every release, and at least monthly, run
`python3 tools/maintainer/audit.py`. It is read-only, checks most of the list
below against the repository and exits 1 if any check fails, and each failing
line names what to fix (its rulesets check needs an admin token). The list:

1. Every open issue has its labels (rule 2 of Triage) and, where it has
   acceptance criteria, a milestone; closed milestones have no open issues.
2. No stale branches remain on the remote (`delete_branch_on_merge` is on; a
   branch of a closed pull request is deleted with a note where its commits
   stay reachable from the pull request's head). A research or Measure branch
   with no pull request is kept while an open issue, an open pull request or a
   discussion names it, since someone may have been pointed at it to run a
   probe or fetch a build. Otherwise, a week after its last commit, its tip is
   pushed to `refs/archive/<date>/` on GitHub, which keeps it off the branch
   list, and into a git bundle the maintainer keeps, with a list of its
   commits, and the branch is then deleted; a new branch from the archive ref
   brings it back. The audit lists such a branch once its last commit is more
   than 7 days old. Before archiving one by hand, search the open threads for
   its name as the audit does.
3. The Actions cache is under its 10 GB limit. `python3
   tools/maintainer/clean_caches.py` (a dry run; `--delete` acts) removes the
   caches of closed pull requests and deleted branches, and `main`'s superseded
   rust-cache generations and CodeQL overlay base databases (per CodeQL version): a new lockfile
   saves a new cache under a new key, and each CodeQL analysis of `main` saves
   a new base database, and the old ones are never read again. `main`'s newest
   two generations of each family, live branches' and open pull requests'
   caches are kept.
4. Workflow runs on `main` are green. A red check is a defect to fix, or an
   issue to file with its cause, and a check that fails only because a service
   is down reports "not measured" rather than failing.
5. Open Dependabot and code scanning alerts are triaged, each fixed or
   dismissed with a reason, and Dependabot watches every lockfile (a pip
   requirements file pinned with hashes among them), Dockerfile, composite
   action and devcontainer in `.github/dependabot.yml` (the audit lists what
   is missing).
6. Discussions and community pull requests have an answer.
7. The rulesets and settings still match what this page describes.
8. [`release-1.0-criteria.md`](release-1.0-criteria.md) agrees with the
   1.0.0 milestone: every open issue under it serves a requirement on the
   page (the audit checks this, and that no pull request sits in the
   milestone), and every status links evidence that is still current.
