- **The MCP server refuses a `tools/list` cursor and `null` arguments.** The
  tool list is one page and the server issues no cursor, so a `tools/list`
  request that carries one now gets -32602 instead of the whole list, as rmcp
  3.13.0's own handlers do. With rmcp 3.13.0, a `tools/call` whose `arguments`
  is `null` gets -32602 from rmcp; before, it reached the tool and came back
  as a tool error about the missing fields.
