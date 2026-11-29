- **Saved faces on Revit's Hermite spline surfaces are meshed.** A
  `HermiteSurf` face, a grid of bicubic Hermite cells, was refused as an
  unsupported surface, and with it the whole body it belongs to. It is now
  read and evaluated (each node's point, tangents along both parameters and
  mixed derivative; past the outer node lines the end cell continues, as the
  faces Revit saves there need) and meshed through the same trimmed-surface
  path as revolved and ruled faces, with its node lines as grid lines. Over
  132 exports of public models (Autodesk's samples from 2014 to 2027, the
  BIM4LCA models and Snowdon Towers), 33 models hold 7,444 such faces: 4,743
  now mesh, and 129 of the 431 bodies holding them now mesh whole. On the
  12 of them scored against Revit's IFC4 export, 30 bodies are newly drawn
  from their saved mesh in place of record boxes 4 to 1,700 times Revit's
  volume: 18 come within 1% of it (Snowdon Towers' bandstand canopy ribs and
  two facade arches), 10 railings within 2% to 23% and two facade crestings
  at 66%. The 99 models without such faces export unchanged. A periodic
  surface is still refused, as is a face whose saved trim does not close
  within the mesher's 1e-7 ft, most of the faces left.
