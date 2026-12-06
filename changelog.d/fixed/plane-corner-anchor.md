- **A plane keeps its own saved corner where a curved face's edge ends on
  the plane just off it.** Where the curved face's end sample lies on the
  plane but up to 3.9e-4 ft from the plane's saved corner, and that corner
  lies on the curved surface to within a tenth of the gap (so the two faces
  differ in where along their shared curve the edge ends, not across it),
  the plane's ring keeps its corner, which its other edges meet. Such a
  face was left out of the element's mesh as `shared edge surface samples
  disagree`. A gap across the curve is still refused. On the Snowdon
  Towers architectural sample a roof goes from 209 open edges to 51 and a
  bleacher slab edge from 72 to 8, with the same points and no edge shared
  by more than two triangles; no other sample changes.
