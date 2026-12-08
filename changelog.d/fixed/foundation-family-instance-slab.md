- **Foundation family instances are `IfcSlab` `BASESLAB`, and wall
  foundations `IfcFooting` `STRIP_FOOTING`.** Every element of the
  Structural Foundations category that was not a floor was written as an
  `IfcFooting` with no `PredefinedType`. Revit 2024's IFC4 exports of
  Autodesk's `rst_basic`, `rst_advanced`, `rac_basic`, DACH and Snowdon
  Towers Structural samples write every pile, round foundation and pile cap
  as `IfcSlab` `BASESLAB` and every wall foundation as `IfcFooting`
  `STRIP_FOOTING`, and saves of 2024 to 2027, whose records name their
  class, are now written the same way: paired by `Tag`, all 458 foundations
  of those five exports (427 family instances, 13 wall foundations and 18
  floors) have Revit's class and `PredefinedType`, where 31 did before.
  Bodies, placements and storeys are unchanged; a slab takes an
  `IfcSlabType` and `Pset_SlabCommon`, and on a 2027 save its `BASESLAB` is
  on its type only, as for other slabs. Saves of 2015 to 2023 are as before.
  A shaft does not cut a foundation family instance written as a slab, as
  in Revit, where a shaft cuts floors, roofs and ceilings; and an "Export
  to IFC As" value of `IfcFooting` on one is reported as not applied.
