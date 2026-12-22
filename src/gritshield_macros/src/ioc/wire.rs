use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, Result};
use crate::core_parser::unwrap_arc_type;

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
        impl ::gritshield::core::ioc::GritWireInjectable for #name {}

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
