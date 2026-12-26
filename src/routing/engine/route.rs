use super::handler::IntoHandler;
use crate::{http::request::HttpMethod, routing::engine::Handler};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CapabilityRegistration {
    pub name: &'static str,
    pub allowed_roles: &'static [&'static str],
}

// Enable the inventory tracking wrapper for this structural layout
inventory::collect!(CapabilityRegistration);

// Globally collected from any file
pub struct AutoRoute {
    pub path: &'static str,
    pub method: HttpMethod,
    pub handler: Handler,
    pub required_role: Option<&'static str>,
    pub capabilities: Option<&'static str>,
    pub request_body_schema: Option<&'static str>,
    pub container_type_id: Option<std::any::TypeId>,
}

// Tell the compiler to create a tracking registry for AutoRoute elements
inventory::collect!(AutoRoute);

/// Param name under which a trailing catch-all (`/**` / `:*`) route exposes
/// the unmatched remainder (segments after the prefix, joined with `/`;
/// `""` when the catch-all matched zero segments). Read it via
/// `RequestContext::catch_all()` instead of reaching into `params`.
pub const CATCH_ALL_PARAM: &str = "*";

// A unified tracking entry for execution RBAC and security parameters
pub struct RouteTarget {
    pub handler: Box<dyn IntoHandler>,
    pub required_role: Option<&'static str>,
    pub param_names: Vec<String>,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            children: HashMap::new(),
            is_end: true,
            methods: HashMap::new(),
            parameter_name: None,
            catch_all: false,
        }
    }
}

pub struct Node {
    pub children: HashMap<String, Node>,
    pub is_end: bool,
    pub methods: HashMap<HttpMethod, RouteTarget>,
    pub parameter_name: Option<String>,
    /// Terminal `**` / `:*` node: matches zero or more remaining segments,
    /// mirroring `PathPattern`'s catch-all semantics.
    pub catch_all: bool,
}

impl Node {
    pub fn new() -> Self {
        Node {
            children: HashMap::new(),
            is_end: false,
            methods: HashMap::new(),
            parameter_name: None,
            catch_all: false,
        }
    }

    pub fn dump_node(&self, depth: usize) {
        let indent = "  ".repeat(depth);
        let methods: Vec<String> = self.methods.keys().map(|m| format!("{:?}", m)).collect();
        let param = self.parameter_name.as_deref().unwrap_or("none");

        println!(
            "{}- [Node] Methods: {:?} | param_name: {}",
            indent, methods, param
        );

        for (key, child) in &self.children {
            println!("{}  └─ Segment: '{}'", indent, key);
            child.dump_node(depth + 2);
        }
    }
}
