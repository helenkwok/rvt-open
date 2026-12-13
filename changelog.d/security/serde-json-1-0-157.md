- **serde_json 1.0.157.** The MCP server reads every request as JSON
  from its standard input, and serde_json 1.0.29 up to 1.0.156 let a
  crafted document get past the 128-level nesting limit and overflow the
  stack (RUSTSEC-2026-0650); the same release also validates a `RawValue`
  taken from a parsed map (RUSTSEC-2026-0649), a type rvt-open does not
  use. Every lockfile now holds 1.0.157, and the library, the MCP server
  and the DWG crate ask for at least that version, so a build without
  the lockfile cannot pick an affected one.
  The same serde_json release also fixes RUSTSEC-2026-0659 (1.0.105 up
  to 1.0.155): reading JSON text straight into a map with `bool` keys
  could build an error message that is not valid UTF-8. rvt-open reads
  no such map.
- **serde 1.0.230.** serde, serde_core and serde_derive 1.0.229 were
  withdrawn from crates.io, so every lockfile now holds 1.0.230, and the
  DWG crate's exact serde requirement moves with it. The library and the
  MCP server keep asking for serde `1`, which a build without the
  lockfile resolves to 1.0.230. 1.0.230 needs Rust 1.71, inside
  rvt-open's minimum of 1.89.
