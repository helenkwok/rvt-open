- **A framing element written as `IfcMember` takes a beam's line and mesh
  quantities, in the member's sets.** A Structural Framing element rvt-open
  writes as `IfcMember` now gets the `Length`, `Span`, `Slope` and `Roll` a
  beam gets from its location line, and the base quantities a beam gets from
  its saved mesh, in `Qto_MemberBaseQuantities` and `Pset_MemberCommon`, and
  its type takes a beam type's `LoadBearing` in `Pset_MemberCommon`. Revit
  2024's export of `rst_advanced` 2019 gives its 22 framing members and their
  types those sets, with the names it writes on its beams. Curtain mullions
  and stair stringers keep their own. `tools/re/framing_usage_vs_ifc.py`
  pairs an export's framing with Revit's by `Tag`. A brace that rvt-open
  turns into a member by its type's layout, after the walk, gets them too.
