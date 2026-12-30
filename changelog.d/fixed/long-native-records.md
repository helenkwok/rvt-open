- **An element with a long native record is read whole.** An element's
  record holds the history of what cut it, so a member with many bolt holes
  can have several hundred thousand values. Most readers stopped at 100,000
  and lost the whole record. The limit now grows with the record's length,
  up to 1,000,000. A short record that asks for more values than it has
  bytes still stops at 100,000, and a caller's limit other than the default
  100,000 is kept. In each of BIM4LCA's four housing models seven more doors have Revit's
  overall width and height, which were empty.
