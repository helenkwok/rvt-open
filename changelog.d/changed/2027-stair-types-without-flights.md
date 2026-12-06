- **A Revit 2027 save's stair types with no flight are `USERDEFINED`.** Revit's
  IFC exporter names a stair from the runs it counts as flights, and counts a
  sketched run only where its path is one line or one curve; a stair whose runs
  are all sketched on longer paths stays `NOTDEFINED`, which the exporter from
  27.3 writes `USERDEFINED` with `NOTDEFINED` as its `ElementType`, as it does a
  flight type. rvt-open now writes a stair type that way on a Revit 2027 save
  where every stair it types has runs that are all sketched on paths of two or
  more segments, read from each run's record, where those runs are exactly the
  stair's runs rvt-open reads and no export parameter sets the stair's type. The
  path read is the run's centre line against Revit's own flight body on the
  BIM4LCA timber office, whose two such stairs Revit 24.0.5 writes `NOTDEFINED`;
  no Revit 2027 export of such a stair is held. `IfcModel` gains
  `stairs_without_flights`, and `UNNAMED_TYPE_USERDEFINED_CLASSES` names
  `IFCSTAIRTYPE` too: code that builds an `IfcModel` with a struct literal
  naming every field adds it, or uses `..Default::default()`.
