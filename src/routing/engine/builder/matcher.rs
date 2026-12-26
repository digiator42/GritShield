use crate::http::request::HttpMethod;
use crate::routing::engine::route::Node;
use crate::routing::engine::{Router, RoutingResult};
use crate::security::xss::UntrustedString;
use std::collections::HashMap;

/// Maximum segment depth the backtracking search will descend. Real routes
/// are nowhere near this; the cap keeps a pathological path (hundreds of
/// thousands of `/`s in a 1 MiB request) from overflowing the call stack.
const MAX_SEARCH_DEPTH: usize = 512;

/// Priority-ordered depth-first search over the trie: literal child, then
/// the (single, merged) `:param` child, then the `*` wildcard, then a
/// trailing catch-all. Backtracking matters: with routes `/a/**` and
/// `/:tenant/dashboard`, the path `/a/dashboard` first walks the literal
/// `a` branch, dead-ends, and must retry through `:tenant` — a greedy
/// walker would 404 a path `PathPattern` (security filters) matches.
///
/// `segments` is the full canonical path split; `pos` is the next segment
/// to consume (also the recursion depth, for the cap).
///
/// On success returns the terminal node (whose method map contains
/// `method`) and the captured parameter values in traversal order. A
/// catch-all terminal additionally captures the remainder — the segments
/// after its prefix joined with `/`, `""` for zero segments — as the last
/// value, aligned with the `"*"` entry registration puts in `param_names`.
/// `method_mismatch` records that some terminal matched structurally with
/// the wrong method, for the `MethodNotAllowed` distinction.
fn search<'a>(
    node: &'a Node,
    segments: &[&str],
    pos: usize,
    method: &HttpMethod,
    captured: &mut Vec<String>,
    method_mismatch: &mut bool,
) -> Option<(&'a Node, Vec<String>)> {
    if pos > MAX_SEARCH_DEPTH {
        return None;
    }

    // Arrived at a catch-all terminal (via a literal `**` segment): it
    // consumes everything remaining, including that `**` segment itself.
    if node.catch_all {
        if node.methods.contains_key(method) {
            let mut captured = captured.clone();
            captured.push(segments[pos.saturating_sub(1)..].join("/"));
            return Some((node, captured));
        }
        if !node.methods.is_empty() {
            *method_mismatch = true;
        }
        return None;
    }

    if pos == segments.len() {
        if node.methods.contains_key(method) {
            return Some((node, captured.clone()));
        }
        if !node.methods.is_empty() {
            *method_mismatch = true;
        }
        // Zero-segment catch-all: `/api/**` must serve `/api`, remainder "".
        if let Some(catch_all) = node.children.get("**").filter(|n| n.catch_all) {
            if catch_all.methods.contains_key(method) {
                let mut captured = captured.clone();
                captured.push(String::new());
                return Some((catch_all, captured));
            }
            if !catch_all.methods.is_empty() {
                *method_mismatch = true;
            }
        }
        return None;
    }

    let segment = segments[pos];

    // 1. Literal child.
    if let Some(child) = node.children.get(segment) {
        if let Some(found) = search(child, segments, pos + 1, method, captured, method_mismatch)
        {
            return Some(found);
        }
    }

    // 2. `:param` child (all param segments merge into one branch).
    if let Some((_, param_node)) = node
        .children
        .iter()
        .find(|(key, _)| key.starts_with(':'))
    {
        captured.push(segment.to_string());
        let found = search(
            param_node,
            segments,
            pos + 1,
            method,
            captured,
            method_mismatch,
        );
        captured.pop();
        if found.is_some() {
            return found;
        }
    }

    // 3. Single-segment wildcard `*` (captures nothing, like PathPattern).
    if let Some(wildcard_node) = node.children.get("*") {
        if let Some(found) = search(
            wildcard_node,
            segments,
            pos + 1,
            method,
            captured,
            method_mismatch,
        ) {
            return Some(found);
        }
    }

    // 4. Trailing catch-all (`**` / `:*`): matches all remaining segments,
    // captured as the remainder after this node's prefix.
    if let Some(catch_all) = node.children.get("**").filter(|n| n.catch_all) {
        if catch_all.methods.contains_key(method) {
            let mut captured = captured.clone();
            captured.push(segments[pos..].join("/"));
            return Some((catch_all, captured));
        }
        if !catch_all.methods.is_empty() {
            *method_mismatch = true;
        }
    }

    None
}

impl Router {
    pub fn match_route<'a>(&'a self, method: &HttpMethod, path: &str) -> RoutingResult<'a> {
        let trimmed_path = path.trim_matches('/');
        let segments: Vec<&str> = if trimmed_path.is_empty() {
            Vec::new()
        } else {
            trimmed_path.split('/').collect()
        };

        let mut captured_values = Vec::new();
        let mut method_mismatch = false;
        match search(
            &self.root,
            &segments,
            0,
            method,
            &mut captured_values,
            &mut method_mismatch,
        ) {
            Some((node, captured)) => {
                let target = node
                    .methods
                    .get(method)
                    .expect("search only returns nodes holding the method");
                // Zip route parameter names with captured URL values
                let mut params = HashMap::new();
                for (name, val) in target.param_names.iter().zip(captured.into_iter()) {
                    params.insert(name.clone(), UntrustedString::new(val));
                }
                RoutingResult::Found(&*target.handler, target.required_role, params)
            }
            None => {
                if method_mismatch {
                    RoutingResult::MethodNotAllowed
                } else {
                    RoutingResult::NotFound
                }
            }
        }
    }
}
