- **serde_json 1.0.157.** The MCP server reads every request as JSON
  from its standard input, and serde_json 1.0.29 up to 1.0.156 let a
  crafted document get past the 128-level nesting limit and overflow the
  stack (RUSTSEC-2026-0650); the same release also validates a `RawValue`
  taken from a parsed map (RUSTSEC-2026-0649), a type rvt-open does not
  use. Every lockfile now holds 1.0.157, and the library, the MCP server
  and the DWG crate ask for at least that version, so a build without
  the lockfile cannot pick an affected one.
