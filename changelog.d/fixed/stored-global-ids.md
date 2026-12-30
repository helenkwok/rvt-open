- **Breaking: an element that stores its own GlobalId keeps it, on Revit 2024
  and later.** Revit's exporter can write an element's IFC GlobalId back into
  the element, and writes that one on its next export. rvt-open always derived
  one from the ElementId, so such an element had another GlobalId than
  Revit's. A copy keeps the value too, so the first element that holds it, by
  ElementId, has it, and the others keep their own; no GlobalId is given to
  two elements, nor one that the project, the site, the building, a storey, a
  type, a roof's slab or a ramp's flight has. A type, an opening or anything
  else written that would be given one an element stores has another. On four BIM4LCA housing models 8 roofs had
  another GlobalId than in Revit's own export, and now none has. What rvt-open
  derives from such an element's GlobalId changes with it: a roof's slabs in
  IFC4 and IFCX, and in IFC4 its openings and those it cuts in a wall. Issues,
  schedules or databases keyed on an old GlobalId need to be matched again, by
  Tag. An opening's Tag is that of the element that cuts it, so one that cuts
  several needs the wall too, and two in the same wall may stay ambiguous. A
  library caller that adds the file's other elements to an IFCX graph
  (`add_revit_elements`) reads them with
  `ifcx_revit_elements::read_for_model`, not `read`. Files of Revit 2023 and
  earlier are unchanged.
