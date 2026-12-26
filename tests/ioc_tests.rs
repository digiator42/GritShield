use std::sync::Arc;
use gritshield::core::ioc::AutoWire; 
use gritshield::{GritComponent, WireContainer, GritWire};

// Mock Dependencies for Testing
#[derive(Clone)]
pub struct MockDatabase {
    pub url: String,
}

#[derive(Clone)]
pub struct MockLogger;

// Mock Component that requires both
#[derive(Clone, GritComponent)]
pub struct MockService {
    pub db: Arc<MockDatabase>,
    pub logger: Arc<MockLogger>,
}

// // ==============================================================================
// // TEST PARADIGM A: DYNAMIC ENGINE / AUTO-WIRE GRAPH VERIFICATION
// // ==============================================================================
#[test]
fn test_dynamic_di_auto_wire_verification() {
    // Submit mock components using framework's provider macro
    gritshield::inject!(MockDatabase, MockDatabase { url: "sqlite::memory:".into() });
    gritshield::inject!(MockLogger, MockLogger);

    // Verify that the graph passes verification successfully
    let verification_result = AutoWire::verify();
    assert!(
        verification_result.is_ok(),
        "Dynamic DI validation failed: {:?}",
        verification_result.err()
    );

    // Boot the container context
    AutoWire::boot_di_container();

    // Pull the resolved service instance out of the global CONTEXT
    let resolved_service = gritshield::core::ioc::CONTEXT
        .resolve::<MockService>();
        
    assert!(resolved_service.is_some(), "Failed to dynamically resolve MockService out of active state context");
    assert_eq!(resolved_service.unwrap().db.url, "sqlite::memory:");
}

// ==============================================================================
// TEST PARADIGM B: STRICT COMPILE-TIME CONTAINER STRUCTURE
// ==============================================================================
#[derive(Clone, WireContainer)]
pub struct TestContainer {
    pub db: Arc<MockDatabase>,
    pub logger: Arc<MockLogger>,
}

// Mock Component that requires both
#[derive(Clone, GritWire)]
pub struct MockTestService {
    pub db: Arc<MockDatabase>,
    pub logger: Arc<MockLogger>,
}

#[test]
fn test_strict_compile_time_wiring() {
    // Assemble the container context manually
    let container = TestContainer {
        db: Arc::new(MockDatabase { url: "postgres://localhost".into() }),
        logger: Arc::new(MockLogger),
    };

    // Statically wire up the component using the generated constructor
    let service = MockTestService::wire(&container);

    // Assert that fields match structural constraints
    assert_eq!(service.db.url, "postgres://localhost");
}

#[derive(Clone, WireContainer)]
pub struct GlobalTestContainer {
    pub db: Arc<MockDatabase>,
}

#[derive(Clone)]
pub struct PrebuiltDb {
    pub url: String,
}

#[gritshield::prebuilt]
fn build_prebuilt_db() -> PrebuiltDb {
    PrebuiltDb { url: "prebuilt://ready".into() }
}

#[derive(Clone)]
pub struct SkipDb {
    pub url: String,
}

#[derive(Clone, GritComponent)]
pub struct SkippedService {
    pub db: Arc<SkipDb>,
    #[grit(skip)]
    pub cache: Option<String>,
}

#[derive(Clone, WireContainer)]
pub struct PlainFieldContainer {
    pub db: Arc<MockDatabase>,
    pub name: String,
    #[grit(skip)]
    pub external: Option<Vec<u8>>,
}

#[test]
fn test_wire_container_components_and_marker() {
    use gritshield::routing::engine::{RequestContext, Router};

    fn assert_wire_injectable<T: gritshield::core::ioc::GritWireInjectable>() {}
    assert_wire_injectable::<MockTestService>();

    let container = Arc::new(GlobalTestContainer {
        db: Arc::new(MockDatabase { url: "wired".into() }),
    });

    let router = Router::with_container(container);
    assert!(router.container.is_some());
    assert!(router.wire_components.len() == 1);

    let mut ctx = RequestContext::new();
    ctx.infra_mut().container = router.container.clone();
    ctx.infra_mut().wire_components = router.wire_components.clone();

    let db = ctx.resolve_strict::<GlobalTestContainer, MockDatabase>();
    assert_eq!(db.url, "wired");
    assert_eq!(ctx.container::<GlobalTestContainer>().db.url, "wired");
    assert_eq!(ctx.wire_resolve::<MockDatabase>().unwrap().url, "wired");
}

#[derive(Clone, WireContainer)]
pub struct RouteContainerA {
    pub db: Arc<MockDatabase>,
}

#[derive(Clone, WireContainer)]
pub struct RouteContainerB {
    pub logger: Arc<MockLogger>,
}

#[gritshield::get("/__strict_a", container = RouteContainerA)]
async fn strict_a(db: Arc<MockDatabase>) -> gritshield::prelude::Response {
    gritshield::prelude::Response::ok(db.url.clone())
}

#[gritshield::get("/__strict_b", container = RouteContainerB)]
async fn strict_b(_logger: Arc<MockLogger>) -> gritshield::prelude::Response {
    gritshield::prelude::Response::ok("logger ok".to_string())
}

#[test]
fn test_typed_router_isolates_containers() {
    use gritshield::routing::engine::Router;

    let a = Arc::new(RouteContainerA {
        db: Arc::new(MockDatabase { url: "a".into() }),
    });
    let router_a = Router::with_container(a);
    assert!(router_a.root.children.contains_key("__strict_a"));
    assert!(!router_a.root.children.contains_key("__strict_b"));

    let b = Arc::new(RouteContainerB {
        logger: Arc::new(MockLogger),
    });
    let router_b = Router::with_container(b);
    assert!(router_b.root.children.contains_key("__strict_b"));
    assert!(!router_b.root.children.contains_key("__strict_a"));

    let all = Router::new();
    assert!(all.root.children.contains_key("__strict_a"));
    assert!(all.root.children.contains_key("__strict_b"));
}

#[derive(Clone, GritWire)]
pub struct CtxWiredController {
    pub db: Arc<MockDatabase>,
}

#[test]
fn test_wire_from_ctx_uses_router_then_context() {
    use gritshield::routing::engine::{RequestContext, Router};

    let container = Arc::new(GlobalTestContainer {
        db: Arc::new(MockDatabase { url: "router".into() }),
    });
    let router = Router::with_container(container);

    let mut ctx = RequestContext::new();
    ctx.infra_mut().container = router.container.clone();
    ctx.infra_mut().wire_components = router.wire_components.clone();

    let wired = CtxWiredController::wire_from_ctx(&ctx);
    assert_eq!(wired.db.url, "router");
}

#[test]
fn test_prebuilt_registers_at_startup() {
    let db = gritshield::core::ioc::CONTEXT.resolve::<PrebuiltDb>().unwrap();
    assert_eq!(db.url, "prebuilt://ready");
}

#[test]
fn test_plain_wire_container_fields_and_skip() {
    let container = PlainFieldContainer {
        db: Arc::new(MockDatabase { url: "plain".into() }),
        name: "wired".into(),
        external: Some(vec![1, 2, 3]),
    };
    let db = <PlainFieldContainer as gritshield::core::ioc::HasComponent<MockDatabase>>::get_component(&container);
    let name = <PlainFieldContainer as gritshield::core::ioc::HasComponent<String>>::get_component(&container);
    assert_eq!(db.url, "plain");
    assert_eq!(*name, "wired");

    gritshield::inject!(SkipDb, SkipDb { url: "skipped".into() });
    AutoWire::boot_di_container();
    let resolved = gritshield::core::ioc::CONTEXT.resolve::<SkippedService>().unwrap();
    assert_eq!(resolved.db.url, "skipped");
    assert_eq!(resolved.cache, None);
}

#[cfg(test)]
mod tests {
    use gritshield::{core::CONTEXT, mock};

use super::*;

    #[derive(Clone)]
    pub struct MockRedisService {
        pub connection_string: String,
    }

    impl MockRedisService {
        pub fn new() -> Self {
            Self {
                connection_string: "mock://localhost:6379".to_string(),
            }
        }
    }

    // Mark it injectable so runtime bounds pass
    gritshield::mark_injectable!(MockRedisService);

    #[test]
    fn test_mock_injection() {
        // Inject mock into the global CONTEXT cache before resolving
        mock!(MockRedisService, MockRedisService::new());

        // Resolve RedisService — hits fast-path in CONTEXT.dependencies
        let redis = CONTEXT.resolve::<MockRedisService>().unwrap();
        
        assert_eq!(redis.connection_string, "mock://localhost:6379");
    }

    #[test]
    fn test_export_diagram() {
        let mermaid_md = AutoWire::export_mermaid();
        println!("Mermaid Output:\n{}", mermaid_md);
    }
}