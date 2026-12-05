- **The beam-line scorer reads a cut beam's Axis curve and cut run.** For a
  beam a column cuts, `tools/re/beam_lines_vs_ifc.py` now says which IFC
  classes Revit's Axis representation holds, whether that curve's length
  equals the location line, Revit's `Length` or its `Span`, how many such
  lines are not level, and, where a probe prints the cut box's run, whether
  `Length` and `Span` equal that run instead of the line, with each distance
  counted by decade. Counts only, in `beam lines:` summary lines. The
  reader is unchanged.
