- **`IfcModel::container_ramps` and `ExportNote::RampFlights`.** `IfcModel`
  gains a public field, `container_ramps` (the ramps written as a container,
  by entity index, serialised as `containerRamp` in the graph form), and
  `ExportNote` a variant, `RampFlights`, with the
  flights written and the container ramps left out. A struct literal of
  `IfcModel` that lists every field needs the new one.
