- **A family file's types and their parameter values are read from its own
  records.** `rvt-info` lists them as `family_type_records` beside the
  `PartAtom` text (`rvt::elements::parameters::family_types_lossy` in the
  library), each value named by the family's definitions, a length with its SI
  value, a material or nested family type by name. On 14 public family files (Revit 2016 to 2027)
  every type `PartAtom` lists is read, and all 201 values the tests compare
  equal it at the precision it prints. Built-in parameters are
  not read, but for the Width and Height of a door or window type.
