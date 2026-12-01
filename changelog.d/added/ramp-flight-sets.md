- **Ramp flights carry their type's name, their width and their type's
  material.** The `IfcRampFlight` a container ramp's body moves to gets what
  Revit's export gives it: `Pset_RampFlightCommon` and
  `Pset_EnvironmentalImpactIndicators`, each holding the ramp type's name as
  its `Reference`; `Qto_RampFlightBaseQuantities.Width`, the ramp's width
  read from its record, beside the `NetVolume` the quantities already gave
  it; and the material the ramp's type names, or `<Unnamed>` where the type
  sets none, as the flight's own material. Measured against Revit's IFC4
  exports of the twelve BIM4LCA models and Snowdon Towers Architectural:
  both `Reference` values equal on 22 of 22 flights (none written before),
  `Width` equal on 20 of 20 (none written before; Snowdon's export writes no
  quantities), and the material equal on 22 of 22 (11 before, where the
  others took `default viewport material` from their saved graphics).
