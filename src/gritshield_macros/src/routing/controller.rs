use crate::core_parser::unwrap_arc_type;
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, ImplItem, ItemFn, ItemImpl, LitStr, Meta, Result, Token, Type};

pub struct ControllerArgs {
    pub base_path: LitStr,
    pub container: Option<Type>,
}

impl Parse for ControllerArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        let base_path: LitStr = input.parse()?;
        let mut container = None;

        while input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            let key: Ident = input.parse()?;
            if key == "container" {
                input.parse::<Token![=]>()?;
                container = Some(input.parse::<Type>()?);
            } else {
                return Err(syn::Error::new_spanned(
                    key,
                    "unknown #[controller] argument; expected `container = Type`",
                ));
            }
        }

        Ok(ControllerArgs { base_path, container })
    }
}

pub struct RouteArgs {
    pub path: LitStr,
    pub required_role: Option<LitStr>,
    pub body: Option<syn::Path>,
    pub container: Option<Type>,
}

impl Parse for RouteArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        let path: LitStr = input.parse()?;
        let mut required_role = None;
        let mut body = None;
        let mut container = None;

        while input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            let key: Ident = input.parse()?;
            if key == "role" || key == "required_role" {
                input.parse::<Token![=]>()?;
                required_role = Some(input.parse::<LitStr>()?);
            } else if key == "body" {
                input.parse::<Token![=]>()?;
                body = Some(input.parse::<syn::Path>()?);
            } else if key == "container" {
                input.parse::<Token![=]>()?;
                container = Some(input.parse::<Type>()?);
            } else {
                return Err(syn::Error::new_spanned(
                    key,
                    "unknown route argument; expected `role`, `body`, or `container = Type`",
                ));
            }
        }

        Ok(RouteArgs { path, required_role, body, container })
    }
}

fn compile_time_resolution(
    arg_name: &Ident,
    arg_type: &Type,
    container_ty: &Type,
) -> (TokenStream, TokenStream) {
    let (is_arc, inner_type) = unwrap_arc_type(arg_type);
    let check = quote! {
        const _: fn() = || {
            fn assert_has_component<C, T>()
            where
                C: ::gritshield::core::ioc::StrictContainer
                    + ::gritshield::core::ioc::HasComponent<T>,
            {}
            assert_has_component::<#container_ty, #inner_type>();
        };
    };
    let binding = quote! {
        let #arg_name: ::std::sync::Arc<#inner_type> =
            ctx.resolve_strict::<#container_ty, #inner_type>();
    };
    let invocation = if is_arc {
        quote! { #arg_name }
    } else {
        quote! { (*#arg_name).clone() }
    };
    (quote! { #check #binding }, invocation)
}

/// `Infra` / `Arc<Infra>` handler parameters are satisfied from the
/// request context's shared infrastructure directly — no DI-container
/// lookup (and no `DependencyEdge`). The binding statement is emitted
/// before the handler call, so `(ctx, infra)` works even though `ctx`
/// is moved into the call.
fn infra_resolution(arg_name: &Ident, arg_type: &Type) -> Option<TokenStream> {
    let ty_str = quote! { #arg_type }.to_string().replace(' ', "");
    if ty_str == "Arc<Infra>" || ty_str.ends_with("::Arc<Infra>") {
        Some(quote! { let #arg_name = ctx.infra.clone(); })
    } else if ty_str == "Infra" || ty_str.ends_with("::Infra") {
        Some(quote! { let #arg_name = (*ctx.infra).clone(); })
    } else {
        None
    }
}

fn unified_resolution(
    arg_name: &Ident,
    arg_type: &Type,
) -> (TokenStream, TokenStream, Type) {
    let (is_arc, inner_type) = unwrap_arc_type(arg_type);
    let resolution = quote! {
        let #arg_name: ::std::sync::Arc<#inner_type> =
            ctx.wire_resolve::<#inner_type>()
                .or_else(|| ::gritshield::core::ioc::CONTEXT.resolve::<#inner_type>())
                .unwrap_or_else(|| panic!(
                    std::concat!("DI Error: Missing component '", std::stringify!(#inner_type), "'")
                ));
    };
    let invocation = if is_arc {
        quote! { #arg_name }
    } else {
        quote! { (*#arg_name).clone() }
    };
    (resolution, invocation, inner_type)
}

pub fn expand_http_method(
    method_name: &str,
    attr: TokenStream,
    item: TokenStream,
) -> Result<TokenStream> {
    let args: RouteArgs = syn::parse2(attr)?;
    let mut input_fn: ItemFn = syn::parse2(item)?;

    let path = args.path;
    let route_container = args.container;
    let route_container_type_id = match &route_container {
        Some(cty) => quote! { Some(std::any::TypeId::of::<#cty>()) },
        None => quote! { None },
    };
    let required_role_opt = match args.required_role {
        Some(lit) => quote! { Some(#lit) },
        None => quote! { None },
    };
    let body_schema = match args.body {
        Some(schema_path) => {
            let schema_name = schema_path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            quote! { Some(#schema_name) }
        }
        None => quote! { None },
    };

    let fn_name = &input_fn.sig.ident;
    let vis = &input_fn.vis;
    let wrapper_name = Ident::new(&format!("{}_wrapper", fn_name), fn_name.span());
    let http_method_ident = Ident::new(method_name, fn_name.span());
    let is_async = input_fn.sig.asyncness.is_some();

    // ─── CAPABILITY ATTRIBUTES ───
    let mut detected_capabilities = vec![];
    let mut runtime_security_injection = quote! {};
    let mut static_compile_fences = vec![];
    let mut route_assigned_capabilities = quote! { None };

    let cap_attr_idx = input_fn
        .attrs
        .iter()
        .position(|attr| attr.path().is_ident("cap"));

    if let Some(index) = cap_attr_idx {
        let attr = &input_fn.attrs[index];
        if let Meta::List(meta_list) = &attr.meta {
            let caps = meta_list.parse_args_with(
                syn::punctuated::Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated,
            )?;

            let mut role_checks = vec![];
            let mut cap_names_raw = Vec::new();

            for cap_ident in caps {
                detected_capabilities.push(cap_ident.clone());
                cap_names_raw.push(cap_ident.to_string());

                static_compile_fences.push(quote! {
                    const _: () = {
                        const fn verify_capability<T: ::gritshield::security::rbac::GritSecurityCheck>() {}
                        let _ = verify_capability::<#cap_ident>();
                    };
                });

                role_checks.push(quote! {
                    for role in <#cap_ident as ::gritshield::security::rbac::GritCapabilityRuntime>::allowed_roles() {
                        if ctx.has_role(role) {
                            authorized = true;
                            break;
                        }
                    }
                });
            }

            let cap_joined_str = cap_names_raw.join(", ");
            route_assigned_capabilities = quote! { Some(#cap_joined_str) };

            runtime_security_injection = quote! {
                let mut authorized = false;
                #(#role_checks)*

                if !authorized {
                    return gritshield::http::response::Response::forbidden(
                        "403 Forbidden - Insufficient capability privileges"
                    );
                }
            };
        }
        input_fn.attrs.remove(index);
    }

    // ─── DETECT IF FIRST PARAMETER IS RequestContext ───
    let mut dependency_resolutions = vec![];
    let mut invocation_args = vec![];
    let mut dependency_inner_types: Vec<Type> = vec![];

    let first_arg_is_ctx = input_fn
        .sig
        .inputs
        .first()
        .and_then(|arg| {
            if let syn::FnArg::Typed(pat_type) = arg {
                if let Type::Path(type_path) = &*pat_type.ty {
                    if let Some(segment) = type_path.path.segments.last() {
                        return Some(segment.ident == "RequestContext");
                    }
                }
            }
            None
        })
        .unwrap_or(false);

    if first_arg_is_ctx {
        invocation_args.push(quote! { ctx });
    }

    // ─── PROCESS REMAINING ARGUMENTS ───
    for (i, arg) in input_fn.sig.inputs.iter().enumerate() {
        if i == 0 && first_arg_is_ctx {
            continue;
        }
        if let syn::FnArg::Typed(pat_type) = arg {
            if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                let arg_name = &pat_ident.ident;
                let arg_type = &pat_type.ty;

                if let Some(resolution) = infra_resolution(arg_name, arg_type) {
                    dependency_resolutions.push(resolution);
                    invocation_args.push(quote! { #arg_name });
                    continue;
                }

                if let Some(container_ty) = &route_container {
                    let (resolution, invocation) =
                        compile_time_resolution(arg_name, arg_type, container_ty);
                    dependency_resolutions.push(resolution);
                    invocation_args.push(invocation);
                    continue;
                }

                let (resolution, invocation, inner_type) = unified_resolution(arg_name, arg_type);
                dependency_resolutions.push(resolution);
                invocation_args.push(invocation);
                dependency_inner_types.push(inner_type);
            }
        }
    }

    // ─── EDGE SUBMISSIONS ───
    let edge_submissions: Vec<TokenStream> = if route_container.is_some() {
        vec![]
    } else {
        dependency_inner_types
            .iter()
            .map(|inner_type| {
                quote! {
                    gritshield::inventory::submit! {
                        gritshield::core::ioc::DependencyEdge {
                            component: std::stringify!(#fn_name),
                            requires: std::stringify!(#inner_type),
                        }
                    }
                }
            })
            .collect()
    };

    // ─── GENERATE HANDLER CALL ───
    let handler_call = if is_async {
        quote! { #fn_name(#(#invocation_args),*).await.into_response() }
    } else {
        quote! { #fn_name(#(#invocation_args),*).into_response() }
    };

    // ─── CAPABILITY CHECKS ───
    let capability_checks = detected_capabilities.iter().map(|cap| {
        quote! {
            const _: () = {
                extern crate self as _downstream;
                const fn verify_capability<T: ::gritshield::security::rbac::GritSecurityCheck>() {}
                let _ = verify_capability::<#cap>();
            };
        }
    });

    // ─── FINAL EXPANSION ───
    Ok(quote! {
        #input_fn

        #vis fn #wrapper_name(ctx: gritshield::routing::engine::RequestContext) -> gritshield::futures::future::BoxFuture<'static, gritshield::http::response::Response> {
            use gritshield::routing::engine::IntoResponse;
            use gritshield::futures::future::FutureExt;

            #(#dependency_resolutions)*
            #(#static_compile_fences)*

            async move {
                #runtime_security_injection
                #handler_call
            }.boxed()
        }

        gritshield::inventory::submit! {
            gritshield::routing::engine::AutoRoute {
                path: #path,
                method: gritshield::http::request::HttpMethod::#http_method_ident,
                handler: #wrapper_name,
                required_role: #required_role_opt,
                capabilities: #route_assigned_capabilities,
                request_body_schema: #body_schema,
                container_type_id: #route_container_type_id,
            }
        }

        #(#edge_submissions)*
        #(#capability_checks)*
    })
}

/// Consolidated engine driving both controller routing paradigms.
///
/// Paradigm A (runtime DI):
///   `#[controller("/api")]`
///   controller resolved via `CONTEXT.resolve::<Self>()`.
///
/// Paradigm B (compile-time DI):
///   `#[controller("/api", container = AppContainer)]`
///   controller resolved via `Self::wire(ctx.container::<AppContainer>())`.
///   A missing `HasComponent<T>` bound on `AppContainer` is a hard compiler error.
pub fn expand_controller(attr: TokenStream, item: TokenStream) -> Result<TokenStream> {
    let args: ControllerArgs = syn::parse2(attr)?;
    let base_path = args.base_path.value();
    let container_ty = args.container; // Option<Type>
    let is_paradigm_b = container_ty.is_some();
    let controller_container_type_id = match &container_ty {
        Some(cty) => quote! { Some(std::any::TypeId::of::<#cty>()) },
        None => quote! { None },
    };

    let mut input_impl: ItemImpl = syn::parse2(item)?;
    let self_ty = &input_impl.self_ty;

    let mut detected_capabilities = vec![];
    let mut inventory_submissions = vec![];

    for item in &mut input_impl.items {
        if let ImplItem::Fn(method) = item {
            let fn_name = &method.sig.ident;

            // ─── Scan for Capability Attributes ───
            let cap_attr_idx = method
                .attrs
                .iter()
                .position(|attr| attr.path().is_ident("cap"));

            let mut runtime_security_injection = quote! {};
            let mut static_compile_fences = vec![];
            let mut route_assigned_capabilities = quote! { None };

            if let Some(index) = cap_attr_idx {
                let attr = &method.attrs[index];
                if let Meta::List(meta_list) = &attr.meta {
                    let caps = meta_list.parse_args_with(
                        syn::punctuated::Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated,
                    )?;

                    let mut role_checks = vec![];
                    let mut cap_names_raw = Vec::new();

                    for cap_ident in caps {
                        detected_capabilities.push(cap_ident.clone());
                        cap_names_raw.push(cap_ident.to_string());

                        static_compile_fences.push(quote! {
                            const _: () = {
                                const fn verify_capability<T: ::gritshield::security::rbac::GritSecurityCheck>() {}
                                let _ = verify_capability::<#cap_ident>();
                            };
                        });

                        role_checks.push(quote! {
                            for role in <#cap_ident as ::gritshield::security::rbac::GritCapabilityRuntime>::allowed_roles() {
                                if ctx.has_role(role) {
                                    authorized = true;
                                    break;
                                }
                            }
                        });
                    }

                    let cap_joined_str = cap_names_raw.join(", ");
                    route_assigned_capabilities = quote! { Some(#cap_joined_str) };

                    runtime_security_injection = quote! {
                        let mut authorized = false;
                        #(#role_checks)*

                        if !authorized {
                            return ::gritshield::http::response::Response::forbidden(
                                "403 Forbidden - Insufficient capability privileges"
                            );
                        }
                    };
                }
                method.attrs.remove(index);
            }

            // ─── Parse HTTP Route Methods ───
            let mut matched_method = None;
            let mut route_args = None;

            method.attrs.retain(|attr| {
                let path = attr.path();
                if path.is_ident("get")
                    || path.is_ident("post")
                    || path.is_ident("put")
                    || path.is_ident("patch")
                    || path.is_ident("delete")
                {
                    matched_method = Some(path.get_ident().unwrap().to_string().to_uppercase());
                    if let Ok(args) = attr.parse_args::<RouteArgs>() {
                        route_args = Some(args);
                    }
                    false
                } else {
                    true
                }
            });

            if let (Some(http_method), Some(args)) = (matched_method, route_args) {
                let sub_path = args.path.value();
                let combined_path = format!("{}{}", base_path, sub_path);

                let required_role_opt = match args.required_role {
                    Some(lit) => quote! { Some(#lit) },
                    None => quote! { None },
                };
                let body_schema = match args.body {
                    Some(schema_path) => {
                        let schema_name = schema_path
                            .segments
                            .last()
                            .map(|s| s.ident.to_string())
                            .unwrap_or_default();
                        quote! { Some(#schema_name) }
                    }
                    None => quote! { None },
                };

                let http_method_ident = Ident::new(&http_method, fn_name.span());
                let wrapper_name = Ident::new(&format!("{}_wrapper", fn_name), fn_name.span());
                let is_async = method.sig.asyncness.is_some();

                // ─── BUILD ARGUMENT DISPATCH ───
                let mut dispatch_checks = vec![];
                let mut dispatch_args = vec![];
                let mut dispatch_dependency_types: Vec<Type> = vec![];

                for arg in method.sig.inputs.iter() {
                    if matches!(arg, syn::FnArg::Receiver(_)) {
                        continue;
                    }

                    if let syn::FnArg::Typed(pat_type) = arg {
                        let arg_name = match &*pat_type.pat {
                            syn::Pat::Ident(pat_ident) => &pat_ident.ident,
                            _ => {
                                return Err(syn::Error::new_spanned(
                                    &*pat_type.pat,
                                    "controller handler parameters must be plain identifiers",
                                ))
                            }
                        };
                        let arg_type = &pat_type.ty;
                        let type_str = quote! { #arg_type }.to_string();

                        if type_str.contains("RequestContext") {
                            dispatch_args.push(quote! { ctx });
                            continue;
                        }

                        if let Some(resolution) = infra_resolution(arg_name, arg_type) {
                            dispatch_checks.push(resolution);
                            dispatch_args.push(quote! { #arg_name });
                            continue;
                        }

                        if let Some(cty) = &container_ty {
                            let (check, invocation) =
                                compile_time_resolution(arg_name, arg_type, cty);
                            dispatch_checks.push(check);
                            dispatch_args.push(invocation);
                            continue;
                        }

                        let (resolution, invocation, inner_type) =
                            unified_resolution(arg_name, arg_type);
                        dispatch_checks.push(resolution);
                        dispatch_args.push(invocation);
                        dispatch_dependency_types.push(inner_type);
                    }
                }

                let has_self = method
                    .sig
                    .inputs
                    .iter()
                    .any(|arg| matches!(arg, syn::FnArg::Receiver(_)));

                // ─── CONTROLLER RESOLUTION: the only paradigm branch ───
                let controller_resolution = if !has_self {
                    quote! { #self_ty::#fn_name(#(#dispatch_args),*) }
                } else if let Some(cty) = &container_ty {
                    // Paradigm B: compile-time wired from the router's container.
                    // Missing HasComponent<T> bound on #cty is a hard compiler error here.
                    quote! {
                        let controller = #self_ty::wire(ctx.container::<#cty>());
                        controller.#fn_name(#(#dispatch_args),*)
                    }
                } else {
                    // No `container = C`: prefer wire_from_ctx (DI-derived types),
                    // fall back to Default::default() for stateless controllers.
                    quote! {
                        let controller = {
                            use ::gritshield::core::ioc::{ViaWire as _, ViaDefault as _};
                            let __ctor = ::gritshield::core::ioc::ControllerCtor::<#self_ty>(::std::marker::PhantomData);
                            (&__ctor).construct(&ctx)
                        };
                        controller.#fn_name(#(#dispatch_args),*)
                    }
                };

                let handler_call = if is_async {
                    quote! { #controller_resolution.await.into_response() }
                } else {
                    quote! { #controller_resolution.into_response() }
                };

                // Paradigm B: controller's field dependencies are proven by
                // HasComponent bounds, not by CONTEXT.resolve, so do NOT emit
                // DependencyEdge for them (would cause false boot-time errors).
                // Paradigm A: emit edges for everything the runtime path resolves.
                let edge_submissions: Vec<TokenStream> = if is_paradigm_b {
                    vec![]
                } else {
                    dispatch_dependency_types
                        .iter()
                        .map(|dep_ty| {
                            quote! {
                                gritshield::inventory::submit! {
                                    gritshield::core::ioc::DependencyEdge {
                                        component: std::stringify!(#fn_name),
                                        requires: std::stringify!(#dep_ty),
                                    }
                                }
                            }
                        })
                        .collect()
                };

                inventory_submissions.push(quote! {
                    fn #wrapper_name(ctx: ::gritshield::routing::engine::RequestContext)
                        -> ::gritshield::futures::future::BoxFuture<'static, ::gritshield::http::response::Response>
                    {
                        use ::gritshield::routing::engine::IntoResponse;
                        use ::gritshield::futures::future::FutureExt;

                        #(#dispatch_checks)*
                        #(#static_compile_fences)*

                        async move {
                            #runtime_security_injection
                            #handler_call
                        }.boxed()
                    }

                    gritshield::inventory::submit! {
                        gritshield::routing::engine::AutoRoute {
                            path: #combined_path,
                            method: gritshield::http::request::HttpMethod::#http_method_ident,
                            handler: #wrapper_name,
                            required_role: #required_role_opt,
                            capabilities: #route_assigned_capabilities,
                            request_body_schema: #body_schema,
                            container_type_id: #controller_container_type_id,
                        }
                    }

                    #(#edge_submissions)*
                });
            }
        }
    }

    // ─── Module-level compile-time capability verification ───
    let security_checks = detected_capabilities.iter().map(|cap| {
        quote! {
            const _: () = {
                const fn verify_capability<T: ::gritshield::security::rbac::GritSecurityCheck>() {}
                let _ = verify_capability::<#cap>();
            };
        }
    });

    Ok(quote! {
        #input_impl

        const _: () = {
            #(#inventory_submissions)*
        };

        #(#security_checks)*
    })
}