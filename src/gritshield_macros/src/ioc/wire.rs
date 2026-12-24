use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, Result};
use crate::core_parser::unwrap_arc_type;
use crate::ioc::component::is_field_skipped;

pub fn expand_grit_wire(input: DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;

    let fields = match input.data {
        Data::Struct(ds) => match ds.fields {
            Fields::Named(f) => f.named,
            _ => return Err(Error::new_spanned(name, "GritWire needs named fields.")),
        },
        _ => return Err(Error::new_spanned(name, "GritWire needs a struct.")),
    };

    let mut trait_bounds = vec![];
    let mut static_resolutions = vec![];
    let mut bindings = vec![];
    let mut ctx_resolutions = vec![];
    let mut ctx_resolutions_bindings = vec![];
    let mut edges = vec![];

    for field in fields {
        let field_name = field.ident.unwrap();
        let field_type = field.ty;

        if is_field_skipped(&field.attrs) {
            static_resolutions.push(quote! {
                #field_name: <#field_type as ::gritshield::core::ioc::GritSkippable>::skipped()
            });
            ctx_resolutions.push(quote! {
                #field_name: <#field_type as ::gritshield::core::ioc::GritSkippable>::skipped()
            });
            continue;
        }

        let (is_arc, inner_type) = unwrap_arc_type(&field_type);

        trait_bounds.push(quote! {
            C: ::gritshield::core::ioc::HasComponent<#inner_type>
        });

        let binding = quote::format_ident!("__wired_{}", field_name);
        bindings.push(quote! {
            let #binding: ::std::sync::Arc<#inner_type> =
                <C as ::gritshield::core::ioc::HasComponent<#inner_type>>::get_component(container);
        });

        let ctx_binding = quote::format_ident!("__wired_ctx_{}", field_name);
        ctx_resolutions_bindings.push(quote! {
            let #ctx_binding: ::std::sync::Arc<#inner_type> =
                ctx.wire_resolve::<#inner_type>()
                    .or_else(|| ::gritshield::core::ioc::CONTEXT.resolve::<#inner_type>())
                    .unwrap_or_else(|| panic!(
                        std::concat!("DI Error: Missing component '", std::stringify!(#inner_type), "' for '", std::stringify!(#name), "'")
                    ));
        });

        if is_arc {
            static_resolutions.push(quote! { #field_name: #binding });
            ctx_resolutions.push(quote! { #field_name: #ctx_binding });
        } else {
            static_resolutions.push(quote! { #field_name: (*#binding).clone() });
            ctx_resolutions.push(quote! { #field_name: (*#ctx_binding).clone() });
        }

        edges.push(quote! {
            ::gritshield::inventory::submit! {
                ::gritshield::core::ioc::DependencyEdge {
                    component: std::stringify!(#name),
                    requires: std::stringify!(#inner_type),
                }
            }
        });
    }

    Ok(quote! {
        impl ::gritshield::core::ioc::GritWireInjectable for #name {
            fn wire_from_ctx(ctx: &::gritshield::routing::engine::RequestContext) -> std::sync::Arc<Self> {
                #(#ctx_resolutions_bindings)*
                std::sync::Arc::new(Self {
                    #(#ctx_resolutions),*
                })
            }
        }

        impl #name {
            /// Wires dependencies strictly at compile-time.
            /// Fails to compile if the container lacks a required dependency.
            pub fn wire<C>(container: &C) -> std::sync::Arc<Self>
            where
                C: ::gritshield::core::ioc::StrictContainer,
                #(#trait_bounds),*
            {
                #(#bindings)*
                std::sync::Arc::new(Self {
                    #(#static_resolutions),*
                })
            }

            /// Wires dependencies from the router's container, falling back to
            /// the dynamic runtime `CONTEXT` for anything not registered there.
            pub fn wire_from_ctx(ctx: &::gritshield::routing::engine::RequestContext) -> std::sync::Arc<Self> {
                <Self as ::gritshield::core::ioc::GritWireInjectable>::wire_from_ctx(ctx)
            }
        }

        #(#edges)*
    })
}
