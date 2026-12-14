- **A vertical framing element gets no `Slope`.** rvt-open wrote the angle
  of its location line, 90 degrees, in its common set. Revit 2024's and
  Revit 2026's IFC4 exports of `rst_advanced`'s 2019 save write 0 on its 10
  vertical members, and the line's angle on its 12 sloped ones. Where
  Revit's 0 comes from is not read, so the value is left out.
