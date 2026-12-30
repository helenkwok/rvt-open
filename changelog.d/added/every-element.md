- **Every element saved in a file, by its class and `UniqueId`.** `rvt-elements --all`,
  `elements::saved_elements_lossy` and `_strict` and Python's `saved_elements()` list them on
  Revit 2015 to 2027, also those that become nothing in an export: curtain grid lines, top
  rails, groups, views and types, each with its level, phases, owner and design option where it
  has them. An element that can't be read is counted in a warning.
- **`rvt-elements --large-model`.** It opens a file with the same limits as
  `rvt-ifc --large-model`.
