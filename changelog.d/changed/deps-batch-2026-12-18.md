- **Compound-file reading moves to `cfb` 0.17.0.** A file whose DIFAT lists
  the same FAT sector more than once is now refused instead of being read
  into a FAT larger than the file; the zero padding some writers leave in a
  DIFAT is still skipped. Directory links that point nowhere are read as no
  link. When two sector chains run into the same sector, the chain that
  reaches it first keeps it and the other is cut there: bytes before the cut
  read as before, and a read past it fails. The reader keeps its permissive
  mode, so a file that opens today still opens unless its DIFAT repeats a
  sector.
- **Schedule export moves to `rust_xlsxwriter` 0.106.0**, which fixes
  `_xHHHH_` escaping in some document properties and the formatting of
  numbers in custom properties. The schedule `.xlsx` files are otherwise
  unchanged.
