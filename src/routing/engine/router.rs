use crate::core::event_bus::EventBus;
use crate::core::job_queue::{JobStorage, MemoryJobQueue};
use crate::core::{get_env, init_from_env, AutoWire};
use crate::middleware::{AfterRequestHook, Middleware};
use crate::routing::engine::Node;
use crate::routing::IntoHandler;
use crate::security::errors::{default_framework_error_handler, GlobalErrorHandler};
use crate::security::filter_chain::SecurityFilterChain;
use crate::security::telemetry::SystemTelemetry;
use crate::security::xss::UntrustedString;
use sea_orm::DatabaseConnection;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

pub enum RoutingResult<'a> {
    Found(
        &'a dyn IntoHandler,
        Option<&'static str>,
        HashMap<String, UntrustedString>,
    ),
    MethodNotAllowed,
    NotFound,
}

pub struct Router {
    pub root: Node,
    pub middlewares: Vec<Box<dyn Middleware>>,
    pub security_chains: Vec<SecurityFilterChain>,
    pub db: Option<Arc<DatabaseConnection>>,
    pub after_hooks: Vec<Box<dyn AfterRequestHook>>,
    pub global_error_handler: GlobalErrorHandler,
    pub telemetry: SystemTelemetry,
    pub event_bus: Arc<EventBus>,
    pub job_queue: Arc<dyn JobStorage>,
    pub role_registry: HashMap<String, &'static str>,
    pub role_inheritance: Arc<HashMap<String, Vec<String>>>,
    pub enable_lifecycle_logs: bool,
    pub secret_key: String,
    pub container: Option<Arc<dyn std::any::Any + Send + Sync>>,
    pub wire_components: Arc<HashMap<std::any::TypeId, Arc<dyn std::any::Any + Send + Sync>>>,
}

impl Router {
    /// Strict Paradigm B entry point: attaches `Arc<C>` to every request without
    /// global state and mounts only auto-routes for `C` (plus framework routes).
    pub fn with_container<C: crate::core::ioc::WireContainerComponents>(
        container: Arc<C>,
    ) -> Self {
        let wire_components = Arc::new(crate::core::ioc::WireContainerComponents::components(&container));
        let mut router = Self::with_container_filter(Some(std::any::TypeId::of::<C>()));
        router.container = Some(container);
        router.wire_components = wire_components;
        router
    }

    fn with_container_filter(filter: Option<std::any::TypeId>) -> Self {
        let enable_lifecycle_logs = init_from_env();

        AutoWire::boot_di_container();

        let secret_key = get_env("JWT_SECRET", &Uuid::new_v4().to_string());

        let mut router = Router {
            root: Node::new(),
            middlewares: Vec::new(),
            security_chains: Vec::new(),
            db: None,
            after_hooks: Vec::new(),
            global_error_handler: GlobalErrorHandler {
                handler: Some(default_framework_error_handler),
            },
            telemetry: SystemTelemetry::new(),
            event_bus: Arc::new(EventBus::init()),
            job_queue: Arc::new(MemoryJobQueue::new()),
            role_registry: HashMap::new(),
            role_inheritance: Arc::new(HashMap::new()),
            enable_lifecycle_logs,
            secret_key,
            container: None,
            wire_components: Arc::new(HashMap::new()),
        };

        router.event_bus.auto_discover();

        // Register auto routes
        router.register_auto_routes(filter);

        // Build chains declared with #[security_chain]
        router.register_security_chains();

        // Register admin routes
        #[cfg(feature = "admin")]
        router.register_admin_routes();

        // Register swagger routes
        #[cfg(feature = "swagger")]
        router.register_swagger_routes();

        // Register the MCP transport surface
        #[cfg(feature = "mcp")]
        router.register_mcp_routes();

        router
    }

    pub fn new() -> Self {
        Self::with_container_filter(None)
    }

    pub fn debug_dump_tree(&self) {
        println!("\n========= [ROUTER TRIE DUMP] =========");
        self.root.dump_node(0);
        println!("=====================================\n");
    }
}
