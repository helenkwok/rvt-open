- **A Revit 2027 save's flight types for sketched runs are `USERDEFINED`.**
  Revit's IFC exporter from 27.3 writes a stair flight type whose run style it
  cannot name as `USERDEFINED`, with `NOTDEFINED` as its `ElementType`, where
  earlier exporters wrote `NOTDEFINED`. rvt-open now writes a flight type that
  way on a Revit 2027 save where every flight it types is a sketched run, read
  from the run cell its native record holds. Winder runs, which Revit names
  `WINDER`, and runs whose record isn't read stay `NOTDEFINED`. Stair types
  are taken only by the narrower rule of the next entry: the `NOTDEFINED` stair
  types on the models scored include floors and ladders written as `IfcStair`,
  which have no runs. An exporter older than 27.3 still writes `NOTDEFINED`, and the file
  doesn't say which exporter read it. On every release, a sketched run's
  flight is `NOTDEFINED` even where all its treads give one shape, as Revit
  names a flight by its run's style (no model read so far has such a run). `IfcModel` gains `sketched_runs`: code
  that builds an `IfcModel` with a struct literal naming every field adds it,
  or uses `..Default::default()`.
