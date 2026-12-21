use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    Attribute, Data, DeriveInput, Error, Fields, Ident, LitStr, Meta, Result, Token, Type,
};
use crate::core_parser::unwrap_arc_type;

// ---- Attribute parsing ----------------------------------------------------

#[derive(Default)]
struct GritWireAttrs {
    container: Option<Type>,
    routes: Vec<RouteSpec>,
}

struct RouteSpec {
    path: LitStr,
    method: Ident,   // GET, POST, ...
    handler: Ident,  // controller method name
}

impl Parse for RouteSpec {
    fn parse(input: ParseStream) -> Result<Self> {
        let content;
        syn::parenthesized!(content in input);
        let path: LitStr = content.parse()?;
        content.parse::<Token![,]>()?;
        let method: Ident = content.parse()?;
        content.parse::<Token![,]>()?;
        let handler: Ident = content.parse()?;
        Ok(RouteSpec { path, method, handler })
    }
}

impl Parse for GritWireAttrs {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut out = GritWireAttrs::default();
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            if key == "container" {
                input.parse::<Token![=]>()?;
                out.container = Some(input.parse()?);
            } else if key == "routes" {
                let content;
                syn::parenthesized!(content in input);
                let specs: Punctuated<RouteSpec, Token![,]> =
                    content.parse_terminated(RouteSpec::parse, Token![,])?;
                out.routes.extend(specs);
            } else {
                return Err(Error::new_spanned(
                    key,
                    "unknown GritWire attribute; expected `container = Type` or `routes(...)`",
                ));
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(out)
    }
}

fn parse_grit_attrs(attrs: &[Attribute]) -> Result<GritWireAttrs> {
    let mut out = GritWireAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("grit") { continue; }
        let Meta::List(list) = &attr.meta else {
            return Err(Error::new_spanned(attr, "expected #[grit(...)]"));
        };
        let parsed: GritWireAttrs = syn::parse2(list.tokens.clone())?;
        if parsed.container.is_some() { out.container = parsed.container; }
        out.routes.extend(parsed.routes);
    }
    Ok(out)
}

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

    for field in fields {
        let field_name = field.ident.unwrap();
        let field_type = field.ty;
        let (is_arc, inner_type) = unwrap_arc_type(&field_type);

        trait_bounds.push(quote! {
            C: ::gritshield::core::ioc::HasComponent<#inner_type>
        });

        let binding = quote::format_ident!("__wired_{}", field_name);
        bindings.push(quote! {
            let #binding: ::std::sync::Arc<#inner_type> =
                <C as ::gritshield::core::ioc::HasComponent<#inner_type>>::get_component(container);
        });

        if is_arc {
            static_resolutions.push(quote! { #field_name: #binding });
        } else {
            static_resolutions.push(quote! { #field_name: (*#binding).clone() });
        }
    }

    Ok(quote! {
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
        }
    })
}