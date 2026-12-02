- **`IfcModel::ramp_flight_widths`.** `IfcModel` gains a public field,
  `ramp_flight_widths` (each container ramp's width in feet, by the ramp's
  entity index, serialised as `rampFlightWidth` in the graph form), which
  the export writes on the ramp's flight. A struct literal of `IfcModel`
  that lists every field needs the new one.
