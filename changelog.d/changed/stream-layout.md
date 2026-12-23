- **Breaking: the code that reads a stream's stored pages is written
  again.** Revit puts 353 bytes that are not data after every 64,896 of a
  long stream. The code that left them out was written with another
  project's analysis of a third-party library at hand, which is not an
  accepted source. A separate contributor has now worked the layout out
  from the stored bytes of 15 public files alone and written
  `rvt::stream_layout`, and `CLEANROOM.md` holds the correction. Gone from
  `rvt::compression` are the three page constants,
  `is_checksum_paged_stream`, `is_revit_paged_loader_candidate` and
  `strip_revit_page_checksums`. In their place are
  `stream_layout::{DATA_LEN, GAP_LEN, UNIT_LEN}`, `uses_chunked_layout`,
  `strip_layout_gaps` and `strip_layout_gaps_in_place`. The
  stream-evidence harness's JSON moves to schema version 2, without
  `production_strip_matches_experimental`.
