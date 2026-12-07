- **A Revit 2023 save's wall foundations are named from their native record,
  as from 2024.** Recovery reads 2015 to 2023 saves in a branch of its own,
  which ran none of the steps that name types from native records; it now runs
  that step, whose reader keeps its default releases, so it names 2023's alone.
  On Autodesk's `rst_basic` 2023 save the 4 wall foundations take
  `Wall Foundation:<type>:<id>`, an `IfcFootingType` and
  `Pset_FootingCommon.Reference`, as the project's 2024 save writes them. Saves
  of 2015 to 2022 stay unnamed.
