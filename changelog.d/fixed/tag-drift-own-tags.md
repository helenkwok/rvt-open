- **The tag-drift table gives every class its own tag, for the whole
  schema.** `docs/data/tag-drift-2016-2026.csv` held 122 classes, read from
  the first 64 KB of each release's `Formats/Latest`, and each cell was the
  word after the class's name, which is the tag of the class's base: on all
  852 cells the old and new tables both fill, it is one more than the class's
  own tag. The table is now written by the schema grammar
  (`RevitFile::schema_classes`, where a tag is the class's definition
  ordinal) by a new example, `tag_drift`: 4,822 class names, 3,792 classes in
  2016 rising each release to 4,690 in 2026, 3,732 in every release and 33 of
  those on the same tag throughout. Every value in the old table changes, and
  of the 52 classes it showed as gone by 2026, 50 are still in the 2026
  schema. On the `rac_basic_sample_project` and `rst_basic_sample_project` of
  each release 2016 to 2027 the two schemas are identical, and the table is
  the same from either. `docs/data/tag-drift-heatmap.svg` now draws the 150
  classes defined earliest, is valid XML, and keeps its legend inside the
  figure. The ArcWall record docs now say that the tag those records carry,
  `0x0191` in 2023 and `0x019c` in 2024, is the tag `VWall` is defined under;
  `ArcWall`'s own is one less in both releases.
