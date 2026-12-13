- **Walls lose their curtain walls' regions and stop under their roofs as
  Revit's export draws them.** A curtain wall's opening in its wall is now
  written where it was left out: where the curtain wall comes within half a
  foot of the wall's end or beside another wall, clipped to the wall's body;
  where it rises past the wall's top or base, stopped there; and where its
  record's copies disagree, from the current partition's copy. Each such
  opening says so in `OpeningSource`, and a wall the clipped box would cover
  whole is left whole, as Revit leaves it. A wall under a roof drawn from its
  slopes is cut along the roof's underside on Revit 2024 too, and also where
  the roof is drawn from the mesh Revit saved for it. A wall whose base join
  names nothing takes its base up to a floor or roof plate its Join Geometry
  cut names where the plate reaches down to it. On the 27 public models with
  Revit's export, 712 of Revit's 1,420 unfilled wall openings are written
  with Revit's GlobalId (508 before), walls whose top stands more than 5 cm
  above Revit's fall from 100 to 45 and those whose base lies more than 5 cm
  below from 41 to 35, and the walls' elevation area, openings applied, is
  1,842 m2 above Revit's in all (4,480 m2 before). 111 walls are more than
  1 m2 below Revit's (104 before): of the 7 more, 6 by at most 1.9 m2, where
  Revit cuts a curtain wall's opening back or its body otherwise, and one
  whose opening boxes are Revit's own; one base now lies 0.16 m above
  Revit's. The window-to-wall
  ratio of the BIM4LCA permit models, measured the same way on both exports,
  moves from 27.85, 26.26, 17.41 and 17.44% to 27.94, 26.86, 19.24 and 19.74%
  against Revit's 27.99, 26.97, 19.55 and 19.55%.
