- **The real-file test runner can declare which corpora each target reads,
  keep local-only tests apart, and fail on a check that silently read
  nothing.** `tools/ci/test-targets.txt` takes `corpus=`, `local=` and
  `needs:<corpus>=` options and a `local` class; `verify-real-files.sh`
  leaves out a target whose corpora are all absent, runs `local` targets
  only with `--include-local`, prints its selection with `--dry-run`, and
  with `RVT_REQUIRE_CORPUS=1` fails on any selected test that prints a skip
  line. No target declares a corpus yet, so CI runs the same targets.
  The Revit 2025 material and parameter tests also read `RVT_R2025_DIR`,
  the office model's parameter check is a test of its own, and the
  tier-one and tier-two project-count checks are two tests.
