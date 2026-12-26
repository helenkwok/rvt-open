- **2D plan elements as Revit's `Export2DElements` writes them
  (`--export-2d-elements`).** With `rvt-ifc --export-2d-elements` or
  `ExportOptions::with_export_2d_elements(true)`, an element's saved model
  lines are written beside its `Body` as an IFC `FootPrint`: an
  `IfcGeometricSet` of `IfcIndexedPolyCurve` items with true arcs, in the
  lines' colour. It's off by default, as "Export 2D plan view elements" is in
  Revit, and needs the saved-graphics pass. So far only the lines of
  Site-category elements are read, such as the markings of a sports field.
  An element with more than 4,096 curves, or too many or too deeply nested
  graphics nodes to walk, has none, and a file holds at most 500,000 points. **Breaking:** `IfcModel` (`plan_footprints`),
  `ConvertOptions` (`export_2d_elements`) and `SavedElement`
  (`plan_markings`) each have a new public field; a literal that names every
  field needs it, or `..Default::default()` where the type has one. The idea
  and the first version are Li Yanxu's (@WallanceLee).
