- **A beam ends where Revit cuts it, not at the end of its location line.**
  Revit cuts a beam back where it meets a column or another beam, and
  rvt-open drew it on to the column's centre. On Revit 2023 to 2027 its ends
  now come from the mesh Revit saved for it, where that mesh is one closed
  piece. The beam keeps its line, its section and its `Length`, and its record
  says `BodyEndsSource`. Against Revit's own exports, the beams and members
  with Revit's exact extents go from 555 to 941 of 942 on Snowdon Towers
  Structural and from 216 to 340 of 372 on the 2024 `rst_basic` (both local
  only), and none on the models scored is further from Revit than before. A
  beam whose closed mesh has another section or other ends is drawn from the
  mesh. Not fixed: a sloped beam with curved faces and ends not square to it
  keeps its body along the line, and a rolled steel section is still written
  without its rounded corners, so its volume is a few percent low.
