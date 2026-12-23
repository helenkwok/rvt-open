- **Areas on a Level with a large area plan have their bodies.** Revit's
  plan topology of a scheme on a Level was read only from a graph of up to
  100,000 values, so the plan of a Level holding a few hundred Areas was not
  read, and every Area of it whose lines could not be read without it had no
  body (`boundary_lines_not_readable`). Plans are now read up to 1,000,000
  values, as plan views are. On a 6,659-Area model, 145 Areas had a body and
  6,286 now do. Of the other 373, 312 fail Revit's own check of the loop's
  area against the area Revit saves, 40 have no storey above, 18 name lines
  outside their scheme and Level, 2 have no readable lines, and 1, whose
  region was read, is written without a body and without a reason. Models
  whose plans were already read give the same export.
