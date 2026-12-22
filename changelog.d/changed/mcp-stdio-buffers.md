- **The MCP server now frees excess buffer space after large messages.**
  With `rmcp` 3.16.0, a large request or response no longer keeps an
  oversized buffer allocated for the rest of the session.
