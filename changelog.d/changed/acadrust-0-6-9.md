- **DWG files saved as 2007 or older keep their annotative-decomposition
  layers.** The DWG reader moves from `acadrust` 0.6.8 to 0.6.9. AutoCAD
  writes `<layer> @ <n>` layers when it saves annotative objects to a 2007 or
  older DWG; an entity on such a layer now reads on it rather than on the
  base layer, so its SVG group is named after it (`0 @ 1` rather than `0`).
  Geometry, colours and drawing order are unchanged. In the ACadSharp
  samples this changes the model-space SVG of the 2000, 2004 and 2007 files
  only.
