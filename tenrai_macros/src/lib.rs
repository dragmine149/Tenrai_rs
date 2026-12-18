//! Extended macros for when macros aren't enough

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{Attribute, Expr, Ident, Item, Lit, Meta, parse_macro_input};

fn replace_doc(attr: &mut Attribute, name: &str) {
    if !attr.path().is_ident("doc") {
        return;
    }

    let Meta::NameValue(meta) = &attr.meta else {
        return;
    };

    let Expr::Lit(expr_lit) = &meta.value else {
        return;
    };

    let Lit::Str(doc) = &expr_lit.lit else {
        return;
    };

    let replaced = doc.value().replace("{{STRUCT}}", name);
    *attr = syn::parse_quote!(#[doc = #replaced]);
}

fn replace_attrs(attrs: &mut [Attribute], name: &str) {
    for attr in attrs {
        replace_doc(attr, name);
    }
}

/// Proc-macro designed to replace documentation allowing for more flexibility.
///
/// This is useful in cases where `#["some doc string for " $thing " and more doc string"]` is not possible.
///
/// # Supported:
/// - Replacing `{{STRUCT}}` with the attribute provided, or the name of the struct/trait found.
/// 	- impl
/// 	- struct
/// 	- trait
///
#[proc_macro_attribute]
pub fn struct_docs(args: TokenStream, input: TokenStream) -> TokenStream {
    let name = if args.is_empty() {
        None
    } else {
        let ident = parse_macro_input!(args as Ident);
        Some(ident.to_string())
    };

    let mut item = parse_macro_input!(input as Item);

    let default_name = match &item {
        Item::Struct(item_struct) => item_struct.ident.to_string(),
        Item::Impl(item_impl) => item_impl.self_ty.to_token_stream().to_string(),
        Item::Trait(item_trait) => item_trait.ident.to_string(),
        _ => {
            return syn::Error::new_spanned(
                item,
                "`struct_doc` supports structs/impl/trait blocks",
            )
            .to_compile_error()
            .into();
        }
    };

    let name = name.as_deref().unwrap_or(&default_name);

    match &mut item {
        Item::Struct(item_struct) => {
            replace_attrs(&mut item_struct.attrs, name);
            for field in &mut item_struct.fields {
                replace_attrs(&mut field.attrs, name);
            }
        }
        Item::Impl(item_impl) => {
            replace_attrs(&mut item_impl.attrs, name);
            for impl_item in &mut item_impl.items {
                match impl_item {
                    syn::ImplItem::Fn(item_fn) => {
                        replace_attrs(&mut item_fn.attrs, name);
                    }
                    syn::ImplItem::Const(item_const) => {
                        replace_attrs(&mut item_const.attrs, name);
                    }
                    syn::ImplItem::Type(item_type) => {
                        replace_attrs(&mut item_type.attrs, name);
                    }
                    _ => {}
                }
            }
        }
        Item::Trait(item_trait) => {
            replace_attrs(&mut item_trait.attrs, name);
            for method in &mut item_trait.items {
                match method {
                    syn::TraitItem::Const(trait_item_const) => {
                        replace_attrs(&mut trait_item_const.attrs, name);
                    }
                    syn::TraitItem::Fn(trait_item_fn) => {
                        replace_attrs(&mut trait_item_fn.attrs, name);
                    }
                    syn::TraitItem::Type(trait_item_type) => {
                        replace_attrs(&mut trait_item_type.attrs, name);
                    }
                    _ => {}
                }
            }
        }
        _ => unreachable!(),
    }

    quote!(#item).into()
}
