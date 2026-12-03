- **`tools/ci/measure-reference-models.sh` filters Autodesk's samples by
  name, and runs no probe on a sample whose site position stays out of its
  output.** A `MEASURE_MODELS` pattern starting `sample-`, matched against
  the folder each sample is written to (`sample-<year>-<file>`), keeps only
  the samples it matches; a sample left out is neither exported nor probed.
  A filter with no such pattern keeps every sample, as before. A probe on a
  Snowdon Towers sample writes a "not run" line instead of what it read.
