#!/usr/bin/env bash
# Tests the Hybrid Analysis section tools/ci/online-scan.sh writes for scans.md, against a mocked API:
# a curl and a sleep on PATH answer from the JSON below, so nothing is sent anywhere and no key is real.
# Cases: quick scan and sandbox run, a quick scan that never reports finishing, quick scan only (the archive has no sandbox environment, or the
# key's quota is used up), a key the API refuses, and no key. Each must leave a well-formed table, exit 0,
# and never write the key into the section or onto curl's command line.
set -euo pipefail
script=$(cd "$(dirname "$0")" && pwd)/online-scan.sh
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/dist"
cat > "$tmp/bin/sleep" <<'SH'
#!/bin/sh
exit 0
SH
# Answers by the URL (the last argument) and $MOCK: ok, quota (quota used up), unfinished (the quick scan
# never reports finishing) or refused (HTTP 403).
cat > "$tmp/bin/curl" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$MOCK_ARGV"
for url; do :; done
[ "$MOCK" = refused ] && { echo "curl: (22) The requested URL returned error: 403" >&2; exit 22; }
case $url in
  */key/current) echo '{"auth_level_name":"restricted"}' ;;
  */key/submission-quota) [ "$MOCK" = quota ] && q=true || q=false; echo "{\"detonation\":{\"quota_reached\":$q}}" ;;
  */quick-scan/file) echo '{"id":"qs1"}' ;;
  */quick-scan/qs1) [ "$MOCK" = unfinished ] && f=false || f=true; echo '{"finished":'"$f"',"scanners_v2":{"crowdstrike_ml":{"name":"CrowdStrike Falcon Static Analysis (ML)","status":"no-result"},"metadefender":{"name":"Metadefender","status":"clean"},"virustotal":null}}' ;;
  */submit/file) echo '{"job_id":"6763c0ffee0123456789abcd","environment_id":330}' ;;
  *) exit 22 ;;
esac
SH
chmod +x "$tmp/bin/"*
# The wasm archive's name holds a | (a ref can), which must not split its row.
for a in rvt-open-v9.9.9-x86_64-unknown-linux-gnu.tar.gz 'rvt-open-wasm-v9.9.9|x.tar.gz'; do echo "$a" > "$tmp/dist/$a"; done
key=mock-key-not-real-0123456789
fail=0
check() { # case, key, expected lines...
  local c=$1 k=$2 md=$tmp/$1.md; shift 2
  : > "$tmp/argv"
  if ! MOCK=$c MOCK_ARGV=$tmp/argv HYBRID_ANALYSIS_API_KEY=$k PATH="$tmp/bin:$PATH" \
      "$script" hybrid-analysis "$md" "$tmp/dist"/*.tar.gz > "$tmp/$c.log" 2>&1; then
    echo "FAIL $c: exited non-zero"; fail=1
  fi
  for want; do grep -qF -- "$want" "$md" || { echo "FAIL $c: no line containing: $want"; fail=1; }; done
  # Every table row has the header's four columns.
  sed 's/\\|//g' "$md" | awk -F'|' '/^\|/ && NF != 6 { print "FAIL '"$c"': bad row: " $0; bad=1 } END { exit bad }' || fail=1
  [ "$(grep -c '^| `' "$md")" = 2 ] || { echo "FAIL $c: expected 2 archive rows"; fail=1; }
  if grep -qF "$key" "$md" "$tmp/argv"; then echo "FAIL $c: key in the section or on curl's command line"; fail=1; fi
  echo "--- $c"; cat "$md"
}
# shellcheck disable=SC2016 # the backticks are Markdown, not a command
linux='| `rvt-open-v9.9.9-x86_64-unknown-linux-gnu.tar.gz` |'
quick='CrowdStrike Falcon Static Analysis (ML) no-result, Metadefender clean'
# shellcheck disable=SC2016 # the backticks are Markdown, not a command
check ok "$key" "| File | Quick scan | Falcon Sandbox | Report |" \
  "$linux $quick | submitted (Linux (Ubuntu 24.04, 64 bit), environment 330), https://hybrid-analysis.com/sample/" \
  '| `rvt-open-wasm-v9.9.9\|x.tar.gz` |'" $quick | not submitted: no matching environment | https://hybrid-analysis.com/sample/"
check quota "$key" "$linux $quick | not submitted: the key's submission quota is used up |"
check unfinished "$key" "$linux not finished when checked: $quick |"
check refused "$key" "$linux failed | submission failed (Linux (Ubuntu 24.04, 64 bit)) |"
check none "" "Not run: no API key was configured." "$linux not scanned | not submitted | |"
[ "$fail" = 0 ] && echo "online-scan-test: all cases pass"
exit "$fail"
