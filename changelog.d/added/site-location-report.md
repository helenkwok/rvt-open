- **`rvt-info --site` reports a project's site.** Its latitude and
  longitude, the internal origin's position in shared coordinates (feet)
  and the turn of the internal x axis from the shared one, as a
  `=== site ===` block and as `site` in `--json` (described in
  `docs/schemas/summary.schema.json`). It is off by default, since a real
  project's site gives its building's address away; with `--redact` the
  site is the marker `<redacted: site location>`, and a folder inventory
  refuses the flag. The same from the library (`RevitFile::site_location`),
  Python (`site_location_json()`) and the browser build (`info` with
  `site: true`). `tools/re/site_vs_ifc.py` compares an export's site with
  Revit's export of the same model (latitude, longitude, the site
  placement's turn and location, and true north) without printing the
  values.
