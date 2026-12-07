- **On a Revit 2015 to 2023 save, a wall foundation is an `IfcFooting`
  `STRIP_FOOTING`, as from 2024.** Those saves' element records name no class,
  so every Structural Foundations element was written as an `IfcFooting` with
  no predefined type; a wall foundation's class (`ContFooting`) now comes from
  its native record, read without decoding its graph. On a held-out Revit 2021
  project all 11 wall foundations read take the class and predefined type of
  Revit's own export. A family instance of the category stays an `IfcFooting`
  on those saves, as Revit 2015's export writes one (BIMcollab's structural
  example, 16 of 16), and does not take 2024's `IfcSlab` `BASESLAB`. A wall
  foundation on a 2015 to 2022 save still has no type and a generic name.
