use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, Path};

pub fn generate_builders(
    entity_module: &TokenStream,
    extended_ident: &Ident,
    all_builder_name: &Ident,
    one_builder_name: &Ident,
    parsed_has_many: &[(String, Path)],
    parsed_has_one: &[(String, Path)],
    parsed_belongs_to: &[(String, Path, Option<String>)],
) -> TokenStream {
    let has_many_idents: Vec<Ident> = parsed_has_many
        .iter()
        .map(|(f, _)| Ident::new(&format!("load_{}", f), proc_macro2::Span::call_site()))
        .collect();
    let with_many_idents: Vec<Ident> = parsed_has_many
        .iter()
        .map(|(f, _)| Ident::new(&format!("with_{}", f), proc_macro2::Span::call_site()))
        .collect();
    let has_many_fields: Vec<Ident> = parsed_has_many
        .iter()
        .map(|(f, _)| Ident::new(f, proc_macro2::Span::call_site()))
        .collect();
    let relation_many_variants: Vec<Path> =
        parsed_has_many.iter().map(|(_, t)| t.clone()).collect();

    let has_one_idents: Vec<Ident> = parsed_has_one
        .iter()
        .map(|(f, _)| Ident::new(&format!("load_{}", f), proc_macro2::Span::call_site()))
        .collect();
    let with_one_idents: Vec<Ident> = parsed_has_one
        .iter()
        .map(|(f, _)| Ident::new(&format!("with_{}", f), proc_macro2::Span::call_site()))
        .collect();
    let has_one_fields: Vec<Ident> = parsed_has_one
        .iter()
        .map(|(f, _)| Ident::new(f, proc_macro2::Span::call_site()))
        .collect();
    let belongs_to_idents: Vec<Ident> = parsed_belongs_to
        .iter()
        .map(|(f, _, _)| Ident::new(&format!("load_{}", f), proc_macro2::Span::call_site()))
        .collect();
    let with_belongs_idents: Vec<Ident> = parsed_belongs_to
        .iter()
        .map(|(f, _, _)| Ident::new(&format!("with_{}", f), proc_macro2::Span::call_site()))
        .collect();
    let belongs_to_fields: Vec<Ident> = parsed_belongs_to
        .iter()
        .map(|(f, _, _)| Ident::new(f, proc_macro2::Span::call_site()))
        .collect();
    let relation_belongs_variants: Vec<Path> = parsed_belongs_to
        .iter()
        .map(|(_, t, _)| t.clone())
        .collect();

    let relation_one_variants: Vec<Path> = parsed_has_one.iter().map(|(_, t)| t.clone()).collect();

    let none_initializers = quote! {
        #( #has_many_fields: ::std::option::Option::None, )*
        #( #has_one_fields: ::std::option::Option::None, )*
        #( #belongs_to_fields: ::std::option::Option::None, )*
    };

    // Luxury Navigation Properties Vectors
    let with_nested_many_idents: Vec<Ident> = parsed_has_many
        .iter()
        .map(|(f, _)| {
            Ident::new(
                &format!("with_{}_nested", f),
                proc_macro2::Span::call_site(),
            )
        })
        .collect();

    let nested_many_closure_fields: Vec<Ident> = parsed_has_many
        .iter()
        .map(|(f, _)| Ident::new(&format!("closure_{}", f), proc_macro2::Span::call_site()))
        .collect();

    // Dynamically derive downstream builders and records by replacing standard naming endings
    let target_builders: Vec<Path> = parsed_has_many
        .iter()
        .map(|(_, path)| {
            let mut p = path.clone();
            if let Some(last) = p.segments.last_mut() {
                last.ident = Ident::new("GritAllQueryBuilder", proc_macro2::Span::call_site());
            }
            p
        })
        .collect();

    let filtering_methods = quote! {
        pub fn filter(mut self, condition: ::gritshield::deps::sea_orm::Condition) -> Self {
            use ::gritshield::deps::sea_orm::QueryFilter;
            self.query = self.query.filter(condition);
            self
        }

        pub fn where_eq<C, V>(mut self, col: C, val: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.eq(val));
            self
        }

        pub fn where_ne<C, V>(mut self, col: C, val: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.ne(val));
            self
        }

        pub fn where_gt<C, V>(mut self, col: C, val: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.gt(val));
            self
        }

        pub fn where_ge<C, V>(mut self, col: C, val: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.gte(val));
            self
        }

        pub fn where_lt<C, V>(mut self, col: C, val: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.lt(val));
            self
        }

        pub fn where_le<C, V>(mut self, col: C, val: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.lte(val));
            self
        }

        pub fn where_in<C, I, V>(mut self, col: C, values: I) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            I: IntoIterator<Item = V>,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.is_in(values));
            self
        }

        pub fn where_not_in<C, I, V>(mut self, col: C, values: I) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            I: IntoIterator<Item = V>,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.is_not_in(values));
            self
        }

        pub fn where_between<C, V>(mut self, col: C, low: V, high: V) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
            V: Into<::gritshield::deps::sea_orm::Value>,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.between(low, high));
            self
        }

        pub fn where_null<C>(mut self, col: C) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.is_null());
            self
        }

        pub fn where_not_null<C>(mut self, col: C) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.is_not_null());
            self
        }

        pub fn where_like<C>(mut self, col: C, pattern: impl Into<::std::string::String>) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.like(pattern.into()));
            self
        }

        pub fn where_contains<C>(mut self, col: C, value: impl AsRef<str>) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.like(::std::format!("%{}%", value.as_ref())));
            self
        }

        pub fn where_starts_with<C>(mut self, col: C, value: impl AsRef<str>) -> Self
        where
            C: ::gritshield::deps::sea_orm::ColumnTrait,
        {
            use ::gritshield::deps::sea_orm::{ColumnTrait, QueryFilter};
            self.query = self.query.filter(col.like(::std::format!("{}%", value.as_ref())));
            self
        }
    };

    quote! {
        #[derive(::std::clone::Clone, ::std::fmt::Debug, ::serde::Deserialize)]
        pub struct #extended_ident {
            #[serde(flatten)]
            pub core: #entity_module::Model,
            #(
                pub #has_many_fields: ::std::option::Option<::std::vec::Vec<<#relation_many_variants as ::gritshield::deps::sea_orm::EntityTrait>::Model>>,
            )*
            #(
                pub #has_one_fields: ::std::option::Option<<#relation_one_variants as ::gritshield::deps::sea_orm::EntityTrait>::Model>,
            )*
            #(
                pub #belongs_to_fields: ::std::option::Option<<#relation_belongs_variants as ::gritshield::deps::sea_orm::EntityTrait>::Model>,
            )*

            // Keep this purely as an internal processing bucket during query building execution stages
            pub nested_relations: ::std::collections::HashMap<::std::string::String, ::gritshield::deps::serde_json::Value>,
        }

        // Custom Serialization Engine that flattens relations back into predictable root paths
        impl ::serde::Serialize for #extended_ident {
            fn serialize<S>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                // Serialize the inner core Model structure into a flexible json value object map
                let mut core_value = ::gritshield::deps::serde_json::to_value(&self.core)
                    .map_err(::serde::ser::Error::custom)?;

                if let ::gritshield::deps::serde_json::Value::Object(mut map) = core_value {

                    // Process HasMany fields: serialize flat data only if a nested version hasn't overridden it
                    #(
                        if !self.nested_relations.contains_key(stringify!(#has_many_fields)) {
                            if let ::std::option::Option::Some(ref val) = self.#has_many_fields {
                                if let ::std::result::Result::Ok(json_val) = ::gritshield::deps::serde_json::to_value(val) {
                                    map.insert(::std::string::String::from(stringify!(#has_many_fields)), json_val);
                                }
                            }
                        }
                    )*

                    // Process HasOne fields
                    #(
                        if !self.nested_relations.contains_key(stringify!(#has_one_fields)) {
                            if let ::std::option::Option::Some(ref val) = self.#has_one_fields {
                                if let ::std::result::Result::Ok(json_val) = ::gritshield::deps::serde_json::to_value(val) {
                                    map.insert(::std::string::String::from(stringify!(#has_one_fields)), json_val);
                                }
                            }
                        }
                    )*

                    // Process BelongsTo fields
                    #(
                        if !self.nested_relations.contains_key(stringify!(#belongs_to_fields)) {
                            if let ::std::option::Option::Some(ref val) = self.#belongs_to_fields {
                                if let ::std::result::Result::Ok(json_val) = ::gritshield::deps::serde_json::to_value(val) {
                                    map.insert(::std::string::String::from(stringify!(#belongs_to_fields)), json_val);
                                }
                            }
                        }
                    )*

                    // Overwrite/Inject all fully hydrated nested structures cleanly directly into the root map.
                    // This naturally avoids double comments lists and masks the internal 'nested_relations' key name.
                    for (key, value) in &self.nested_relations {
                        map.insert(key.clone(), value.clone());
                    }

                    map.serialize(serializer)
                } else {
                    core_value.serialize(serializer)
                }
            }
        }

        impl ::std::ops::Deref for #extended_ident {
            type Target = #entity_module::Model;
            fn deref(&self) -> &Self::Target { &self.core }
        }

        impl ::std::ops::DerefMut for #extended_ident {
            fn deref_mut(&mut self) -> &mut Self::Target { &mut self.core }
        }

        impl ::std::convert::From<#extended_ident> for #entity_module::Model {
            fn from(record: #extended_ident) -> Self {
                record.core
            }
        }

        impl ::std::convert::From<&#extended_ident> for #entity_module::Model {
            fn from(record: &#extended_ident) -> Self {
                record.core.clone()
            }
        }

        // RAQB (Relation All Query Builder)
        pub struct #all_builder_name<'a> {
            db: &'a ::gritshield::deps::sea_orm::DatabaseConnection,
            query: ::gritshield::deps::sea_orm::Select<#entity_module::Entity>,
            #( #has_many_idents: bool, )*
            #( #has_one_idents: bool, )*
            #( #belongs_to_idents: bool, )*

            // Allocation storage for luxury chaining functions
            #( #nested_many_closure_fields: ::std::option::Option<::std::boxed::Box<dyn Fn(#target_builders<'a>) -> #target_builders<'a> + ::std::marker::Send + ::std::marker::Sync + 'a>>, )*
        }

        impl<'a> #all_builder_name<'a> {
            pub fn new(db: &'a ::gritshield::deps::sea_orm::DatabaseConnection, query: ::gritshield::deps::sea_orm::Select<#entity_module::Entity>) -> Self {
                Self {
                    db,
                    query,
                    #( #has_many_idents: false, )*
                    #( #has_one_idents: false, )*
                    #( #belongs_to_idents: false, )*
                    #( #nested_many_closure_fields: ::std::option::Option::None, )*
                }
            }

            #( pub fn #with_many_idents(mut self) -> Self { self.#has_many_idents = true; self } )*
            #( pub fn #with_one_idents(mut self) -> Self { self.#has_one_idents = true; self } )*
            #( pub fn #with_belongs_idents(mut self) -> Self { self.#belongs_to_idents = true; self } )*

            // Zero-boilerplate nesting injection function
            #(
                pub fn #with_nested_many_idents<F>(mut self, loader_logic: F) -> Self
                where
                    F: Fn(#target_builders<'a>) -> #target_builders<'a> + ::std::marker::Send + ::std::marker::Sync + 'a
                {
                    self.#has_many_idents = true;
                    self.#nested_many_closure_fields = ::std::option::Option::Some(::std::boxed::Box::new(loader_logic));
                    self
                }
            )*

            pub async fn execute(mut self) -> ::std::result::Result<::std::vec::Vec<#extended_ident>, ::gritshield::deps::sea_orm::DbErr> {
                use ::gritshield::deps::sea_orm::{EntityTrait, QuerySelect};
                let core_models = self.query.clone().all(self.db).await?;
                let mut ids = ::std::vec::Vec::new();
                let mut records_map = ::std::collections::HashMap::new();

                for m in core_models {
                    let id = m.id;
                    ids.push(id);
                    records_map.insert(id, #extended_ident { core: m, nested_relations: ::std::collections::HashMap::new(), #none_initializers });
                }

                #(
                    if self.#has_many_idents {
                        let pairs = self.query.clone().find_with_related(<#relation_many_variants>::default()).all(self.db).await?;
                        for (core_model, related) in pairs {
                            if let Some(rec) = records_map.get_mut(&core_model.id) { rec.#has_many_fields = ::std::option::Option::Some(related); }
                        }
                    }
                )*

                #(
                    if self.#has_one_idents {
                        let pairs = self.query.clone().find_also_related(<#relation_one_variants>::default()).all(self.db).await?;
                        for (core_model, opt_related) in pairs {
                            if let Some(rec) = records_map.get_mut(&core_model.id) { rec.#has_one_fields = opt_related; }
                        }
                    }
                )*
                #(
                    if self.#belongs_to_idents {
                        let pairs = self.query.clone().find_also_related(<#relation_belongs_variants>::default()).all(self.db).await?;
                        for (core_model, opt_related) in pairs {
                            if let Some(rec) = records_map.get_mut(&core_model.id) { rec.#belongs_to_fields = opt_related; }
                        }
                    }
                )*

                // Automated Sub-tree Batch Loading Processing Strategy
                #(
                    if let ::std::option::Option::Some(closure) = self.#nested_many_closure_fields {
                        let mut all_child_ids = ::std::vec::Vec::new();
                        for rec in records_map.values() {
                            if let ::std::option::Option::Some(children) = &rec.#has_many_fields {
                                for child in children {
                                    all_child_ids.push(child.id);
                                }
                            }
                        }

                        if !all_child_ids.is_empty() {
                            use ::gritshield::deps::sea_orm::{QueryFilter, ColumnTrait};
                            let target_query = <#relation_many_variants as EntityTrait>::find()
                                .filter(<#relation_many_variants as EntityTrait>::Column::Id.is_in(all_child_ids));

                            let target_builder = #target_builders::new(self.db, target_query);
                            let configured_builder = (closure)(target_builder);
                            let extended_children = configured_builder.execute().await?;

                            let mut children_map = ::std::collections::HashMap::new();
                            for ext_child in extended_children {
                                children_map.insert(ext_child.core.id, ext_child);
                            }

                            for rec in records_map.values_mut() {
                                if let ::std::option::Option::Some(children) = &rec.#has_many_fields {
                                    let mut back_mapped = ::std::vec::Vec::new();
                                    for child in children {
                                        if let Some(ext_child) = children_map.get(&child.id) {
                                            back_mapped.push(ext_child.clone());
                                        }
                                    }
                                    let json_blob = ::gritshield::deps::serde_json::to_value(back_mapped).unwrap();
                                    rec.nested_relations.insert(::std::string::String::from(stringify!(#has_many_fields)), json_blob);
                                }
                            }
                        }
                    }
                )*

                let mut results = ::std::vec::Vec::new();
                for id in ids {
                    if let Some(rec) = records_map.remove(&id) { results.push(rec); }
                }
                ::std::result::Result::Ok(results)
            }

            pub async fn fetch(self) -> ::std::result::Result<::std::vec::Vec<#extended_ident>, ::gritshield::deps::sea_orm::DbErr> {
                self.execute().await
            }

            pub async fn fetch_one(self) -> ::std::result::Result<#extended_ident, ::gritshield::deps::sea_orm::DbErr> {
                let mut results = self.execute().await?;
                if results.is_empty() {
                    ::std::result::Result::Err(::gritshield::deps::sea_orm::DbErr::RecordNotFound("Record not found".to_string()))
                } else {
                    ::std::result::Result::Ok(results.remove(0))
                }
            }

            pub async fn fetch_optional(self) -> ::std::result::Result<::std::option::Option<#extended_ident>, ::gritshield::deps::sea_orm::DbErr> {
                let mut results = self.execute().await?;
                if results.is_empty() {
                    ::std::result::Result::Ok(::std::option::Option::None)
                } else {
                    ::std::result::Result::Ok(::std::option::Option::Some(results.remove(0)))
                }
            }

            pub async fn count(self) -> ::std::result::Result<u64, ::gritshield::deps::sea_orm::DbErr> {
                use ::gritshield::deps::sea_orm::PaginatorTrait;
                self.query.count(self.db).await
            }

            pub async fn exists(self) -> ::std::result::Result<bool, ::gritshield::deps::sea_orm::DbErr> {
                let count = self.count().await?;
                ::std::result::Result::Ok(count > 0)
            }

            // --- Query Filtering Enhancements ---
            #filtering_methods

            pub fn limit(mut self, limit: u64) -> Self {
                use ::gritshield::deps::sea_orm::QuerySelect;
                self.query = self.query.limit(limit);
                self
            }

            pub fn offset(mut self, offset: u64) -> Self {
                use ::gritshield::deps::sea_orm::QuerySelect;
                self.query = self.query.offset(offset);
                self
            }

            pub fn order_by_asc<C>(mut self, col: C) -> Self
            where C: ::gritshield::deps::sea_orm::ColumnTrait {
                use ::gritshield::deps::sea_orm::QueryOrder;
                self.query = self.query.order_by_asc(col);
                self
            }

            pub fn order_by_desc<C>(mut self, col: C) -> Self
            where C: ::gritshield::deps::sea_orm::ColumnTrait {
                use ::gritshield::deps::sea_orm::QueryOrder;
                self.query = self.query.order_by_desc(col);
                self
            }
        }

        impl<'a> ::std::future::IntoFuture for #all_builder_name<'a> {
            type Output = ::std::result::Result<::std::vec::Vec<#extended_ident>, ::gritshield::deps::sea_orm::DbErr>;
            type IntoFuture = ::gritshield::futures::future::BoxFuture<'a, Self::Output>;
            fn into_future(self) -> Self::IntoFuture { ::std::boxed::Box::pin(self.execute()) }
        }

        // ROQB (Relation One Query Builder)
        pub struct #one_builder_name<'a> {
            db: &'a ::gritshield::deps::sea_orm::DatabaseConnection,
            query: ::gritshield::deps::sea_orm::Select<#entity_module::Entity>,
            #( #has_many_idents: bool, )*
            #( #has_one_idents: bool, )*
            #( #belongs_to_idents: bool, )*
            #( #nested_many_closure_fields: ::std::option::Option<::std::boxed::Box<dyn Fn(#target_builders<'a>) -> #target_builders<'a> + ::std::marker::Send + ::std::marker::Sync + 'a>>, )*
        }

        impl<'a> #one_builder_name<'a> {
            pub fn new(db: &'a ::gritshield::deps::sea_orm::DatabaseConnection, query: ::gritshield::deps::sea_orm::Select<#entity_module::Entity>) -> Self {
                Self {
                    db,
                    query,
                    #( #has_many_idents: false, )*
                    #( #has_one_idents: false, )*
                    #( #belongs_to_idents: false, )*
                    #( #nested_many_closure_fields: ::std::option::Option::None, )*
                }
            }

            #( pub fn #with_many_idents(mut self) -> Self { self.#has_many_idents = true; self } )*
            #( pub fn #with_one_idents(mut self) -> Self { self.#has_one_idents = true; self } )*
            #( pub fn #with_belongs_idents(mut self) -> Self { self.#belongs_to_idents = true; self } )*

            #(
                pub fn #with_nested_many_idents<F>(mut self, loader_logic: F) -> Self
                where
                    F: Fn(#target_builders<'a>) -> #target_builders<'a> + ::std::marker::Send + ::std::marker::Sync + 'a
                {
                    self.#has_many_idents = true;
                    self.#nested_many_closure_fields = ::std::option::Option::Some(::std::boxed::Box::new(loader_logic));
                    self
                }
            )*

            pub async fn execute(self) -> ::std::result::Result<::std::option::Option<#extended_ident>, ::gritshield::deps::sea_orm::DbErr> {
                use ::gritshield::deps::sea_orm::{EntityTrait, QuerySelect};
                let opt_model = self.query.clone().one(self.db).await?;
                let core_model = match opt_model {
                    ::std::option::Option::Some(m) => m,
                    ::std::option::Option::None => return ::std::result::Result::Ok(::std::option::Option::None),
                };

                let mut rec = #extended_ident { core: core_model, nested_relations: ::std::collections::HashMap::new(), #none_initializers };

                #(
                    if self.#has_many_idents {
                        let pairs = self.query.clone().find_with_related(<#relation_many_variants>::default()).all(self.db).await?;
                        if let ::std::option::Option::Some((_, related)) = pairs.into_iter().next() { rec.#has_many_fields = ::std::option::Option::Some(related); }
                    }
                )*

                #(
                    if self.#has_one_idents {
                        let pairs = self.query.clone().find_also_related(<#relation_one_variants>::default()).all(self.db).await?;
                        if let ::std::option::Option::Some((_, opt_related)) = pairs.into_iter().next() { rec.#has_one_fields = opt_related; }
                    }
                )*
                #(
                    if self.#belongs_to_idents {
                        let pairs = self.query.clone().find_also_related(<#relation_belongs_variants>::default()).all(self.db).await?;
                        if let ::std::option::Option::Some((_, opt_related)) = pairs.into_iter().next() { rec.#belongs_to_fields = opt_related; }
                    }
                )*
                #(
                    if let ::std::option::Option::Some(closure) = self.#nested_many_closure_fields {
                        if let ::std::option::Option::Some(children) = &rec.#has_many_fields {
                            let all_child_ids: ::std::vec::Vec<_> = children.iter().map(|c| c.id).collect();
                            if !all_child_ids.is_empty() {
                                use ::gritshield::deps::sea_orm::{QueryFilter, ColumnTrait};
                                let target_query = <#relation_many_variants as EntityTrait>::find()
                                    .filter(<#relation_many_variants as EntityTrait>::Column::Id.is_in(all_child_ids));
                                let target_builder = #target_builders::new(self.db, target_query);
                                let configured_builder = (closure)(target_builder);
                                let extended_children = configured_builder.execute().await?;

                                let mut children_map = ::std::collections::HashMap::new();
                                for ext_child in extended_children {
                                    children_map.insert(ext_child.core.id, ext_child);
                                }

                                let mut back_mapped = ::std::vec::Vec::new();
                                for child in children {
                                    if let Some(ext_child) = children_map.get(&child.id) {
                                        back_mapped.push(ext_child.clone());
                                    }
                                }
                                let json_blob = ::gritshield::deps::serde_json::to_value(back_mapped).unwrap();
                                rec.nested_relations.insert(::std::string::String::from(stringify!(#has_many_fields)), json_blob);
                            }
                        }
                    }
                )*

                ::std::result::Result::Ok(::std::option::Option::Some(rec))
            }

            // Alias for backward compatibility on single record queries
            pub async fn fetch(self) -> ::std::result::Result<::std::option::Option<#extended_ident>, ::gritshield::deps::sea_orm::DbErr> {
                self.execute().await
            }

            pub async fn fetch_optional(self) -> ::std::result::Result<::std::option::Option<#extended_ident>, ::gritshield::deps::sea_orm::DbErr> {
                self.execute().await
            }

            pub async fn fetch_one(self) -> ::std::result::Result<#extended_ident, ::gritshield::deps::sea_orm::DbErr> {
                match self.execute().await? {
                    ::std::option::Option::Some(record) => ::std::result::Result::Ok(record),
                    ::std::option::Option::None => ::std::result::Result::Err(::gritshield::deps::sea_orm::DbErr::RecordNotFound("Record not found".to_string())),
                }
            }

            // --- Query Filtering Enhancements ---
            #filtering_methods
        }

        impl<'a> ::std::future::IntoFuture for #one_builder_name<'a> {
            type Output = ::std::result::Result<::std::option::Option<#extended_ident>, ::gritshield::deps::sea_orm::DbErr>;
            type IntoFuture = ::gritshield::futures::future::BoxFuture<'a, Self::Output>;
            fn into_future(self) -> Self::IntoFuture { ::std::boxed::Box::pin(self.execute()) }
        }
    }
}
