# WebSocket Example
Echo, pub/sub, and room-based WebSocket endpoints built with `register_ws!` and `ws_handler!`.
## Run
```bash
cargo run
```
Open http://127.0.0.1:8087, pick an endpoint, connect, and send JSON like `{"user":"u","text":"hi"}`.
## Endpoints
- `/ws/echo` — echoes each message and fans it out to the broadcast channel
- `/ws/broadcast` — publishes to every connected client
- `/ws/room/:room` — room chat; `:room` is read via `ctx.ws_param("room")`

Scopes are isolated: echo, broadcast, and each room only see their own traffic. A plain `GET` on a WebSocket path returns `426 Upgrade Required`.
## Handler pattern
```rust
ws_handler!(
    MyHandler,
    message = ChatMessage,
    on_connect = |ctx: &RequestContext, ws: &WsSink| {
        registry().insert(ws.id(), ws.clone());
        async {}
    },
    on_message = |msg: ChatMessage, _ctx: &RequestContext, ws: WsSink| Box::pin(async move {
        let _ = ws.send(&msg);
    }),
    on_close = |_ctx: &RequestContext, ws: &WsSink| {
        registry().remove(&ws.id());
        async {}
    },
);
register_ws!("/ws/path", |stream, ctx| {
    let (conn, _) = WsConnection::new(MyHandler, ctx);
    conn.run(stream)
});
```
`ws.id()` is a stable per-connection key. `WsSink` sends are queued: `send`, `send_text`, `send_binary`, `close`. Messages are dispatched one at a time per connection in arrival order.
