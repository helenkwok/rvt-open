- **Family instances that use their own geometry take their own type
  GlobalId wherever the file holds them so.** Revit writes an instance drawn
  from its own geometry as its own type, and the reader took that from a slot
  near the end of the instance's `GElement` data object; on longer objects the
  slot sits inside other data, so on the BIM4LCA files 1,543 such columns,
  beams and a casework element took their symbol's shared type. An instance
  whose object lists both a `GInstance` and a `Geometry` sub-object is now
  taken as using its own geometry where it is a column, a structural column,
  structural framing or casework. Other classes keep the old reading: on
  Autodesk's `rst_basic` 2024 save, 26 foundation piles and pile caps hold both
  while Revit shares their type, as Revit's exporter also compares the
  instance's geometry with its symbol's, which isn't read.
