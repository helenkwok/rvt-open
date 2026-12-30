- **Exports do less repeated work and write the same bytes.** Decoding
  works out each class's field plan once and looks it up directly, where
  every decoded object used to compare its field list again. A mesh's
  points and triangles are written straight into the IFC output; the
  faster number formatting falls back to the standard one near a rounding
  tie, so no digit changes. The open file keeps the element table, its
  declared ids and the type records it has read, and several categories
  share one pass over a partition. Objects with more than eight fields are
  searched by name with a binary search, since their names are always
  sorted.
