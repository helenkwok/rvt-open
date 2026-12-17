# Examples

**Using the library.** Start with these. Each runs as-is on the synthetic
project file the repository ships, which has no element records, so it
lists and exports none; CI runs all three on it and on `Revit_IFC5_Einhoven.rvt`
(Revit 2023, from magnetar-io/revit-test-datasets, MIT), where they do:

- [`basics_inspect.rs`](basics_inspect.rs): what a file is (release, build,
  title, last save, schema).
- [`basics_elements.rs`](basics_elements.rs): its building elements, by IFC
  type, with ElementIds.
- [`basics_export.rs`](basics_export.rs): IFC4, glTF, a CSV schedule and the
  export diagnostics.

```sh
cargo run --example basics_inspect -- path/to/model.rvt
```

**Checks and measurements.** These back CI gates and profiling runs:

- [`box_check.rs`](box_check.rs): counts, per sample file and Revit
  category, the elements an export draws as a box, and fails when a count
  rises above the committed baseline.
- [`dhat_schema.rs`](dhat_schema.rs): heap-profiles the schema parser on a
  real Revit file (needs the `dhat-heap` feature).
- [`sun_settings.rs`](sun_settings.rs): prints each file's sun settings and
  view display options as JSON lines; CI runs it on every public sample and
  keeps the output as the `sun-settings` artifact.
- [`full_decode.rs`](full_decode.rs): writes what the schema reader reads
  of a file as JSON facts for `tools/full-decode/full_decode.py`, which
  accounts for every byte and compares the elements and parameter values
  with the file's Revit API dump (docs/full-decode.md).
- [`perf_budget_op.rs`](perf_budget_op.rs): runs one operation per process
  for `tools/perf_budget.py`, which measures its wall time and peak memory.
- [`stream_evidence.rs`](stream_evidence.rs): writes page-strip evidence
  JSON for a Revit file, using the `tools/stream_evidence` harness.
- [`stair_runs.rs`](stair_runs.rs): prints each stair run record's stair,
  run cell class and, for a sketched run, its path, for the stair scorers in
  `tools/re` (`stair_shapes_vs_ifc.py`, `stair_runs_vs_ifc.py`,
  `sketched_paths_vs_ifc.py`).
- [`tag_drift.rs`](tag_drift.rs): writes the cross-release tag table
  (`docs/data/tag-drift-2016-2026.csv`) from one file per release, and with
  `--svg` its heatmap (`docs/data/tag-drift-heatmap.svg`).

Some of these use `rvt::research`, the unstable readers behind the
`unstable-research` feature, which examples get automatically. Expect their
APIs and output to change.
