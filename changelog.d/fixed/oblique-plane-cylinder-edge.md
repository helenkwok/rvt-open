- **A plane and a cylinder meet along a shared edge that crosses the
  cylinder's strips obliquely.** The cylinder cut its strips at points on
  straight chords between the edge's saved samples, off the plane, while
  the plane kept only those samples, so the two meshes did not share a
  boundary there. Both faces now draw the samples and a point on the plane
  and cylinder's own intersection at each strip cut, wherever every saved
  sample of both faces is one point on the plane; otherwise each keeps the
  saved samples as before. On a generated oblique cut the plane goes from
  2 segments to the cylinder's 13. On the 27 public models with Revit's
  export, 459 bodies change and every one has fewer open edges (1,714,883
  to 1,653,663 in the 19 models that change); the bodies within 1% and
  0.01% of Revit's volume and within 0.01 and 0.001 ft of its surface stay
  the same, no body changes its source, and export time is unchanged. On
  Autodesk's 105 samples from 2014 to 2027, 2,508 bodies change in the 84
  models scored against the earlier export, each with fewer open edges, by
  at most 0.0025 ft and 0.19% of their volume.
