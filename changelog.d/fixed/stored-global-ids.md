- **Breaking: an element that stores its own GlobalId keeps it, on Revit
  2024 and later.** Revit's exporter can write an element's IFC GlobalId
  back into the element, and writes that one on its next export. rvt-open
  always derived one from the ElementId, so such an element had another
  GlobalId than Revit's. A copy keeps the value too, so the first element
  that holds it, by ElementId, has it, and the others keep their own; no
  GlobalId is given to two elements. On four BIM4LCA housing models 8 roofs
  had another GlobalId than in Revit's own export, and now none has. What
  rvt-open derives from such an element's GlobalId (a roof's slabs, its
  openings) changes with it, in IFC4 and IFCX alike. Issues, schedules or
  databases keyed on an old GlobalId need to be matched again, by Tag. Files
  of Revit 2023 and earlier are unchanged.
