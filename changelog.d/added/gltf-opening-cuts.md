- **The GLB and the viewer cut each opening out of the element it voids.** A
  door's or window's hole, a wall's profile and cut openings and a floor's
  sketch void are open in the drawn wall or slab, as an IFC viewer draws the
  `IfcRelVoidsElement` the IFC4 file already writes, and lined with their
  reveals. Walls, floors and roofs drawn from Revit's saved graphics were
  open already and are left as Revit cut them; every other host was drawn
  whole. That is most of them with `--no-saved-meshes`: over 126 public
  project files of Revit 2014 to 2027, 4,257 bodies are cut there (4,090
  walls, 145 slabs, 22 coverings), on 106 files, and by default 14 bodies
  on 6 files, whose saved graphics do not decode whole. No body grows and
  none is left open. Against the bodies Revit saved for the same elements,
  with its own cuts, 445 of 877 on ten of those files are within 1% of
  Revit's volume where 10 were; 17 end further from it, their written
  opening being larger than Revit's. Face materials, texture coordinates,
  shared meshes and the scene with rooms are kept, and the seams between
  cut pieces are not drawn as edges. The work is bounded, since a hostile
  file sets how many openings there are: a body past a limit twelve times
  the most any measured body takes, one with an outline too long to
  triangulate, or one reached after the model's shared budget is spent, is
  drawn whole, its mesh's name says so,
  and `rvt-gltf` warns. OBJ and 3D PDF, made from the same meshes, are cut
  the same way; the IFC4, IFCX, USD and `.frag` files do not change.
