use gritshield::prelude::*;
use gritshield::routing::engine::RequestContext;
use gritshield::routing::websocket::{WsError, WsSink};

use dashmap::DashMap;
use tokio::sync::broadcast;

ws_message!(ChatMessage {
    user: String,
    text: String,
    room: Option<String>,
});

ws_message!(BroadcastMessage {
    from: String,
    content: String,
    timestamp: String,
    origin: Option<usize>,
});

static BROADCAST: std::sync::OnceLock<broadcast::Sender<BroadcastMessage>> = std::sync::OnceLock::new();

fn get_broadcast() -> broadcast::Sender<BroadcastMessage> {
    BROADCAST
        .get_or_init(|| broadcast::channel::<BroadcastMessage>(32).0)
        .clone()
}

type ConnId = usize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ConnKey {
    scope: String,
    id: ConnId,
}

static CONNECTIONS: std::sync::OnceLock<DashMap<ConnKey, WsSink>> = std::sync::OnceLock::new();

fn get_connections() -> &'static DashMap<ConnKey, WsSink> {
    CONNECTIONS.get_or_init(DashMap::new)
}

fn broadcast_to(scope: &str, msg: &ChatMessage, skip: Option<ConnId>) {
    for entry in get_connections().iter() {
        if entry.key().scope != scope || Some(entry.key().id) == skip {
            continue;
        }
        let _ = entry.value().send(msg);
    }
}

fn register_conn(scope: &str, sink: &WsSink) {
    get_connections().insert(
        ConnKey {
            scope: scope.to_string(),
            id: sink.id(),
        },
        sink.clone(),
    );
}

fn unregister_conn(scope: &str, id: ConnId) {
    get_connections().remove(&ConnKey {
        scope: scope.to_string(),
        id,
    });
}

fn room_scope(room: &str) -> String {
    format!("room:{room}")
}

fn start_broadcast_listener() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let mut rx = get_broadcast().subscribe();
        tokio::spawn(async move {
            while let Ok(msg) = rx.recv().await {
                let chat = ChatMessage {
                    user: msg.from,
                    text: msg.content,
                    room: None,
                };
                broadcast_to("broadcast", &chat, msg.origin);
            }
        });
    });
}

ws_handler!(
    EchoHandler,
    message = ChatMessage,
    on_connect = |ctx: &RequestContext, ws: &WsSink| {
        info!("[WS] echo connection from {}", ctx.peer_addr);
        register_conn("echo", ws);
        start_broadcast_listener();
        async {}
    },
    on_message = |msg: ChatMessage, ctx: &RequestContext, ws: WsSink| {
        let peer = ctx.peer_addr;
        let tx = get_broadcast();
        Box::pin(async move {
            let origin = ws.id();
            info!("[WS] {} from {}: {}", msg.text, msg.user, peer);

            let _ = ws.send(&ChatMessage {
                user: "server".into(),
                text: format!("echo: {}", msg.text),
                room: msg.room.clone(),
            });
            let _ = tx.send(BroadcastMessage {
                from: msg.user,
                content: msg.text,
                timestamp: chrono::Utc::now().to_rfc3339(),
                origin: Some(origin),
            });
        })
    },
    on_close = |ctx: &RequestContext, ws: &WsSink| {
        info!("[WS] echo closed: {}", ctx.peer_addr);
        unregister_conn("echo", ws.id());
        async {}
    },
    on_error = |err: WsError, ctx: &RequestContext, ws: &WsSink| {
        error!("[WS] echo error for {} (conn {}): {}", ctx.peer_addr, ws.id(), err);
        async {}
    },
);

ws_handler!(
    BroadcastHandler,
    message = ChatMessage,
    on_connect = |ctx: &RequestContext, ws: &WsSink| {
        info!("[WS] broadcast connection from {}", ctx.peer_addr);
        register_conn("broadcast", ws);
        start_broadcast_listener();
        async {}
    },
    on_message = |msg: ChatMessage, _ctx: &RequestContext, ws: WsSink| {
        let tx = get_broadcast();
        Box::pin(async move {
            let origin = ws.id();
            let _ = tx.send(BroadcastMessage {
                from: msg.user,
                content: msg.text,
                timestamp: chrono::Utc::now().to_rfc3339(),
                origin: Some(origin),
            });
            let _ = ws.send(&ChatMessage {
                user: "server".into(),
                text: "broadcast sent".into(),
                room: None,
            });
        })
    },
    on_close = |ctx: &RequestContext, ws: &WsSink| {
        info!("[WS] broadcast closed: {}", ctx.peer_addr);
        unregister_conn("broadcast", ws.id());
        async {}
    },
);

ws_handler!(
    RoomHandler,
    message = ChatMessage,
    on_connect = |ctx: &RequestContext, ws: &WsSink| {
        let room = ctx
            .ws_param("room")
            .map(|s| s.to_string())
            .unwrap_or_else(|| "default".into());
        info!("[WS] room '{}' connection from {}", room, ctx.peer_addr);
        register_conn(&room_scope(&room), ws);
        start_broadcast_listener();
        async {}
    },
    on_message = |msg: ChatMessage, ctx: &RequestContext, ws: WsSink| {
        let room = ctx
            .ws_param("room")
            .map(|s| s.to_string())
            .unwrap_or_else(|| "default".into());
        let scope = room_scope(&room);
        Box::pin(async move {
            let origin = ws.id();
            info!("[WS] room '{}' message from {}: {}", room, msg.user, msg.text);

            let _ = ws.send(&ChatMessage {
                user: "server".into(),
                text: format!("[room: {}] {}", room, msg.text),
                room: Some(room.clone()),
            });
            broadcast_to(
                &scope,
                &ChatMessage {
                    user: "broadcast".into(),
                    text: format!("[room:{room}] {}", msg.text),
                    room: Some(room),
                },
                Some(origin),
            );
        })
    },
    on_close = |ctx: &RequestContext, ws: &WsSink| {
        let room = ctx
            .ws_param("room")
            .map(|s| s.to_string())
            .unwrap_or_else(|| "default".into());
        info!("[WS] room '{}' closed: {}", room, ctx.peer_addr);
        unregister_conn(&room_scope(&room), ws.id());
        async {}
    },
);

mod ws_echo {
    use super::*;
    register_ws!("/ws/echo", |stream, ctx| {
        let (conn, _sink) = WsConnection::new(EchoHandler, ctx);
        conn.run(stream)
    });
}

mod ws_broadcast {
    use super::*;
    register_ws!("/ws/broadcast", |stream, ctx| {
        let (conn, _sink) = WsConnection::new(BroadcastHandler, ctx);
        conn.run(stream)
    });
}

mod ws_room {
    use super::*;
    register_ws!("/ws/room/:room", |stream, ctx| {
        let (conn, _sink) = WsConnection::new(RoomHandler, ctx);
        conn.run(stream)
    });
}
