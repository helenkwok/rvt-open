- **`IfcSite` latitude and longitude are cut as Revit's export cuts them.**
  `RefLatitude` and `RefLongitude` were rounded to the nearest millionth of
  a second; Revit's export cuts each of degrees, minutes, seconds and
  millionths toward zero, so one or both differed from it by one millionth
  of a second. Over the 27 public reference models with Revit's export
  (the BIM4LCA models and Autodesk's sample projects) the latitude
  and longitude now equal Revit's on every model, where they differed on
  20 before; the site's turn, position and true north were already equal
  on all 27.
