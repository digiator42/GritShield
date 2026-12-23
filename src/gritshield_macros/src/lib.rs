extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, ItemFn, ItemImpl, Type};

mod admin;
mod aop;
mod core_parser;
mod event;
mod ioc;
mod job;
mod mcp;
mod repository;
mod routing;
mod sanitizer;
mod security;
mod shield;

#[proc_macro_derive(GritAdmin, attributes(repository))]
pub fn derive_grit_admin(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    admin::expand_admin(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_derive(GritModel, attributes(grit))]
pub fn derive_grit_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    repository::model::expand_model(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_derive(GritRelation, attributes(sea_orm, grit))]
pub fn derive_grit_relation(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    repository::relation::expand_relation(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_derive(GritSchema)]
pub fn derive_grit_schema(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    repository::schema::expand_schema(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_derive(GritComponent, attributes(grit, component))]
pub fn derive_grit_component(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    ioc::component::expand_grit_component(input)
}

#[proc_macro_derive(GritWire)]
pub fn derive_grit_wire(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    ioc::wire::expand_grit_wire(input)
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

#[proc_macro_derive(WireContainer, attributes(grit, component))]
pub fn derive_wire_container(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    ioc::component::expand_wire_container(input).into()
}

#[proc_macro_derive(GritSanitizer, attributes(clean))]
pub fn derive_grit_sanitizer(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    sanitizer::sanitize::expand_grit_sanitizer(input).into()
}

#[proc_macro_derive(GritEvent)]
pub fn derive_grit_event(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    event::register::expand_grit_event(input).into()
}

#[proc_macro_derive(GritJob, attributes(job))]
pub fn derive_grit_job(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    job::register::expand_derive_grit_job(input).into()
}

// ==========================================
// ATTRIBUTE MACROS (Event/Job Queue & DI)
// ==========================================

#[proc_macro_attribute]
pub fn event(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemImpl);
    event::register::expand_event(input).into()
}

#[proc_macro_attribute]
pub fn job(attr: TokenStream, item: TokenStream) -> TokenStream {
    job::register::expand_job(attr, item)
}

#[proc_macro_attribute]
pub fn action(attr: TokenStream, item: TokenStream) -> TokenStream {
    admin::action::expand_action(attr, item)
}

#[proc_macro_attribute]
pub fn component(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_impl = parse_macro_input!(item as ItemImpl);
    ioc::component::expand_component(input_impl)
}

#[proc_macro_attribute]
pub fn prebuilt(_attr: TokenStream, item: TokenStream) -> TokenStream {
    match ioc::prebuilt::expand_prebuilt(item.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

// ==========================================
// ATTRIBUTE MACROS (Security chains)
// ==========================================

#[proc_macro_attribute]
pub fn security_chain(attr: TokenStream, item: TokenStream) -> TokenStream {
    security::expand_security_chain(attr, item)
}

// ==========================================
// ATTRIBUTE MACROS (Model Context Protocol)
// ==========================================

#[proc_macro_attribute]
pub fn mcp_tool(attr: TokenStream, item: TokenStream) -> TokenStream {
    mcp::tool::expand_mcp_tool(attr, item)
}

#[proc_macro_attribute]
pub fn mcp_resource(attr: TokenStream, item: TokenStream) -> TokenStream {
    mcp::expand_mcp_resource(attr, item)
}

#[proc_macro_attribute]
pub fn mcp_prompt(attr: TokenStream, item: TokenStream) -> TokenStream {
    mcp::expand_mcp_prompt(attr, item)
}

// ==========================================
// ATTRIBUTE MACROS (Controllers & Endpoints)
// ==========================================

#[proc_macro_attribute]
pub fn launch(attr: TokenStream, item: TokenStream) -> TokenStream {
    shield::launch::expand_launch(attr, item)
}

#[proc_macro_attribute]
pub fn controller(attr: TokenStream, item: TokenStream) -> TokenStream {
    routing::expand_controller(attr.into(), item.into())
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn get(attr: TokenStream, item: TokenStream) -> TokenStream {
    routing::expand_http_method("GET", attr.into(), item.into())
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn post(attr: TokenStream, item: TokenStream) -> TokenStream {
    routing::expand_http_method("POST", attr.into(), item.into())
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn put(attr: TokenStream, item: TokenStream) -> TokenStream {
    routing::expand_http_method("PUT", attr.into(), item.into())
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn patch(attr: TokenStream, item: TokenStream) -> TokenStream {
    routing::expand_http_method("PATCH", attr.into(), item.into())
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn delete(attr: TokenStream, item: TokenStream) -> TokenStream {
    routing::expand_http_method("DELETE", attr.into(), item.into())
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_attribute]
pub fn catch(attr: TokenStream, item: TokenStream) -> TokenStream {
    shield::catch::expand_catch(attr, item)
}

#[proc_macro_attribute]
pub fn intercept(attr: TokenStream, item: TokenStream) -> TokenStream {
    // Parse the interceptor struct name passed in the attribute, e.g., AuditLogger
    let interceptor_type = parse_macro_input!(attr as Type);

    // Parse the target function
    let input_fn = parse_macro_input!(item as ItemFn);

    aop::intercept::expand_intercept(interceptor_type, input_fn)
}

/// Convenience macro alias so developers can write #[transactional]
#[proc_macro_attribute]
pub fn transactional(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // Expands #[transactional] to #[intercept(::gritshield::aop::TransactionalInterceptor)]
    let interceptor_path: TokenStream =
        quote!(::gritshield::core::aop::TransactionalInterceptor).into();
    intercept(interceptor_path, item)
}