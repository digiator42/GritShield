# MCP Server

GritShield's native MCP server: tools, resources and prompts declared with macros and mounted at `/mcp`.

```bash
cargo run --manifest-path examples/mcp_server/Cargo.toml
curl -s localhost:8080/mcp -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"curl","version":"1"}}}'
curl -s localhost:8080/mcp -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
```

- `src/tools.rs`: `#[mcp_tool(name, service, description, schema, required_role)]` with typed or raw-JSON arguments; `enabled = false` hides and disables a tool.
- `src/resources.rs`: `#[mcp_resource(uri, name, description, mime_type)]` for read-only context; the handler takes zero or one `RequestContext`.
- `src/prompts.rs`: `#[mcp_prompt(name, description, arguments, descriptions)]`; `!` marks required arguments, `?` optional, and the handler takes the whole payload.
- A handler's `Err(...)` becomes a tool result with `isError: true`; reserve JSON-RPC errors for failures where retrying cannot help.
- Discovery is RBAC-filtered: anonymous callers only see `server_status`. Set `JWT_SECRET` and send a bearer token to see the rest; `MCP_REQUIRE_AUTH=true` rejects anonymous callers entirely.
- `/admin/mcp` (JSON at `/admin/api/mcp`) is the capability manager with kill switches and an audit log; log in at `/admin/login` first.
- `MCP_HTTP_PREFIX` changes the transport path; `MCP_STDIO_ROLE` defaults to `Admin` for the stdio transport.
