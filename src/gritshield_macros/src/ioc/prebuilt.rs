use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, ImplItem, Item, ItemFn, ItemImpl, ReturnType, Type};

struct Builder {
    ident: syn::Ident,
    call: TokenStream,
    is_async: bool,
    output: Type,
    self_ty: Option<Type>,
}

fn resolve_self(ty: &Type, self_ty: &Type) -> Type {
    if *ty == syn::parse_quote!(Self) {
        return self_ty.clone();
    }
    if let Type::Path(path) = ty {
        let mut path = path.clone();
        for seg in &mut path.path.segments {
            if let syn::PathArguments::AngleBracketed(args) = &mut seg.arguments {
                for arg in &mut args.args {
                    if let syn::GenericArgument::Type(inner) = arg {
                        *inner = resolve_self(inner, self_ty);
                    }
                }
            }
        }
        return Type::Path(path);
    }
    ty.clone()
}

fn unwrap_result(ty: &Type, self_ty: Option<&Type>) -> (Type, bool) {
    let ty = match self_ty {
        Some(self_ty) => resolve_self(ty, self_ty),
        None => ty.clone(),
    };
    if let Type::Path(path) = &ty {
        if let Some(seg) = path.path.segments.last() {
            if seg.ident == "Result" {
                if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
                    if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                        return (inner.clone(), true);
                    }
                }
            }
        }
    }
    (ty, false)
}

fn parse_builder(item: TokenStream) -> syn::Result<(TokenStream, Builder)> {
    let parsed: Item = syn::parse2(item.clone())?;
    match parsed {
        Item::Fn(ItemFn { sig, .. }) => {
            if !sig.inputs.is_empty() {
                return Err(syn::Error::new_spanned(
                    &sig.inputs,
                    "#[prebuilt] builder functions cannot take arguments",
                ));
            }
            let ReturnType::Type(_, output) = &sig.output else {
                return Err(syn::Error::new_spanned(
                    &sig.output,
                    "#[prebuilt] builder must declare a return type",
                ));
            };
            let name = &sig.ident;
            Ok((
                quote! { #item },
                Builder {
                    ident: name.clone(),
                    call: quote! { #name() },
                    is_async: sig.asyncness.is_some(),
                    output: (**output).clone(),
                    self_ty: None,
                },
            ))
        }
        Item::Impl(ItemImpl { self_ty, items, .. }) => {
            let method = items.iter().find_map(|item| match item {
                ImplItem::Fn(m) if m.sig.ident == "build" => Some(m),
                _ => None,
            }).or_else(|| {
                items.iter().find_map(|item| match item {
                    ImplItem::Fn(m) if m.sig.ident == "new" => Some(m),
                    _ => None,
                })
            });
            let method = method.ok_or_else(|| {
                syn::Error::new_spanned(
                    &self_ty,
                    "#[prebuilt] impl blocks need a `build()` or `new()` associated function",
                )
            })?;
            let has_args = method.sig.inputs.iter().any(|arg| !matches!(arg, FnArg::Receiver(_)));
            if method.sig.receiver().is_some() || has_args {
                return Err(syn::Error::new_spanned(
                    &method.sig.inputs,
                    "#[prebuilt] constructors cannot take arguments",
                ));
            }
            let ReturnType::Type(_, output) = &method.sig.output else {
                return Err(syn::Error::new_spanned(
                    &method.sig.output,
                    "#[prebuilt] constructor must declare a return type",
                ));
            };
            let name = &method.sig.ident;
            Ok((
                quote! { #item },
                Builder {
                    ident: format_ident!("__prebuilt_{}", quote! { #self_ty }.to_string().replace(|c: char| !c.is_alphanumeric(), "_")),
                    call: quote! { <#self_ty>::#name() },
                    is_async: method.sig.asyncness.is_some(),
                    output: (**output).clone(),
                    self_ty: Some((*self_ty).clone()),
                },
            ))
        }
        _ => Err(syn::Error::new_spanned(
            parsed,
            "#[prebuilt] can only be applied to a function or an impl block",
        )),
    }
}

pub fn expand_prebuilt(item: TokenStream) -> syn::Result<TokenStream> {
    let (original, builder) = parse_builder(item)?;
    let (inner_ty, is_result) = unwrap_result(&builder.output, builder.self_ty.as_ref());
    let Builder { ident, call, is_async, .. } = builder;
    let register_fn = format_ident!("__grit_prebuilt_register_{}", ident);

    let call_expr = if is_async {
        quote! {
            ::gritshield::deps::tokio::runtime::Runtime::new()
                .expect("Failed to create Tokio runtime for #[prebuilt]")
                .block_on(async { #call })
        }
    } else {
        call
    };

    let value_expr = if is_result {
        quote! {
            #call_expr.unwrap_or_else(|err| panic!(
                "Failed to build prebuilt component '{}': {:?}",
                std::stringify!(#inner_ty), err
            ))
        }
    } else {
        call_expr
    };

    Ok(quote! {
        #original

        ::gritshield::inventory::submit! {
            ::gritshield::core::ioc::ProvidedComponent {
                name: std::stringify!(#inner_ty),
                kind: ::gritshield::core::ioc::ComponentKind::Singleton,
            }
        }

        #[::gritshield::startup::ctor(unsafe)]
        fn #register_fn() {
            let __value: #inner_ty = #value_expr;
            ::gritshield::core::ioc::AutoWire::component::<#inner_ty>(__value);
        }
    })
}
