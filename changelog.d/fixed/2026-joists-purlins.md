- **Joists and purlins on a Revit 2026 save take the class Revit 2026's
  export gives them.** A framing element whose stored structural usage is 4
  is written as `IfcBeam` `JOIST`, and one whose usage is 5 as `IfcMember`
  `PURLIN`, on the occurrence and its type, where rvt-open wrote `IfcBeam`
  `BEAM` on every release. A file saved by Revit 2026 can be exported only
  by Revit 2026 or later, and Revit 2026's IFC4 export of `rst_basic`'s 2026
  save writes all 198 of its usage-4 framing as `JOIST` and all 102 of its
  usage-5 framing as `PURLIN` members. A purlin's beam sets become member
  sets, and `Pset_ReinforcementBarPitchOfBeam` is left off it, as Revit
  leaves it off a member. `rac_advanced`'s 2026 save, which no Revit export
  here holds, has usage-4 bar joists that move with them. Other releases
  keep `BEAM`; Revit 2027 saves are not taken until a Revit 2027 export's
  framing is measured.
