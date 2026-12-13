- **The MCP server ignores a notification sent before the first request.** With
  rmcp 3.12.1, a notification that arrives before `initialize` (or a
  `server/discover` probe) no longer ends the connection: the server keeps
  waiting for that request. A client that sends only a notification and then
  closes stdin now exits with status 0, like one that closes at once; it exited
  with status 1 before.
