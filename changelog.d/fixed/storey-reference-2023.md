- **A Revit 2023 save's storeys take their Level type's name as
  `Pset_BuildingStoreyCommon.Reference`, as from Revit 2024.** The shared
  native reader of an `ElementId` read only Revit 2024's `m_id.m_id64`; it now
  reads the older `m_id.m_id` too. On Autodesk's 2023 samples each storey's new
  `Reference` equals the same project's 2024 save. The walls reader keeps
  reading only the 2024 shape: reading the older one moved `rme_basic`'s walls
  to a flat cover where its 2024 save steps them.
