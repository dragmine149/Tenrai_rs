use crate::utils::edit_doc;
use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Attribute, Error, Expr, FnArg, Ident, Item, ItemFn, LitStr, Pat, Token, Type,
    parse_macro_input, punctuated::Punctuated,
};

fn replace_doc(attr: &mut Attribute, name: &str) {
    edit_doc(attr, |doc| doc.replace("{{STRUCT}}", name))
}

fn replace_attrs(attrs: &mut [Attribute], name: &str) {
    for attr in attrs {
        replace_doc(attr, name);
    }
}

pub(crate) fn struct_docs(args: TokenStream, input: TokenStream) -> TokenStream {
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

fn make_example(data: &ItemFn, data_arg: Expr, value_arg: Expr) -> String {
    let name = &data.sig.ident;
    let args = &data.sig.inputs;
    let syn::ReturnType::Type(_, ty) = &data.sig.output else {
        return String::default();
    };

    let mut queries = vec![];
    let mut arg_data = vec![];
    for arg in args {
        match arg {
            FnArg::Typed(arg) => match arg.ty.as_ref() {
                Type::Reference(refe) if matches!(refe.elem.as_ref(), Type::Path(path) if path.path.is_ident("u32")) => {
                    arg_data.push(quote::quote! { &1_u32 })
                }
                ty => {
                    if let Type::Path(type_path) = ty {
                        let path = &type_path.path;
                        queries.push(quote::quote! { #path });
                    }
                    arg_data.push(quote::quote! { #ty::default() })
                }
            },
            _ => {}
        }
    }
    let query_data = match queries.is_empty() {
        true => quote::quote! {
            use tenrai::TenraiAPI;
        },
        false => quote::quote! {
        use tenrai::{
            TenraiAPI,
            schemas::query::{
                #(#queries),*
            }
        };
        },
    };

    let result = ty.to_token_stream().to_string().to_lowercase();
    let page_data = match result.contains("paginator") {
        true => quote::quote! { first().unwrap(). },
        false => quote::quote! {},
    };
    let vec_data = match result.contains("vec") {
        true => quote::quote! { first().unwrap(). },
        false => quote::quote! {},
    };
    let assert_data = match value_arg.to_token_stream().to_string() == "overwrite" {
        true => quote::quote! { assert!(data.data.#page_data #vec_data #data_arg);},
        false => {
            quote::quote! { assert_eq!(data.data.#page_data #vec_data #data_arg, #value_arg); }
        }
    };

    let function = syn::parse2(quote::quote! {
    #query_data

    pub async fn fetch() {
        let client = TenraiAPI::new(None);
        let data = client
            .#name(#(#arg_data),*)
            .await
            .expect("Failed to fetch data from API");
        #assert_data
    }
    });
    let formatted = match function {
        Ok(v) => prettyplease::unparse(&v),
        Err(e) => e.to_string(),
    };
    format!(
        "
# Example
```
{formatted}
```"
    )
}

pub(crate) fn example_docs(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(
        args with Punctuated::<LitStr, Token![,]>::parse_terminated
    );
    if args.len() != 2 {
        return Error::new_spanned(args, "`example_docs` requires two args. `Data` and `value`")
            .into_compile_error()
            .into();
    }
    let data_arg: Expr = match syn::parse_str(&args[0].value()) {
        Ok(v) => v,
        Err(e) => return Error::new_spanned(&args[0], e).into_compile_error().into(),
    };
    let value_arg: Expr = match syn::parse_str(&args[1].value()) {
        Ok(v) => v,
        Err(e) => return Error::new_spanned(&args[1], e).into_compile_error().into(),
    };

    let mut data = parse_macro_input!(input as ItemFn);
    let example = make_example(&data, data_arg, value_arg);

    let Some(doc_elm) = data
        .attrs
        .iter_mut()
        .filter(|v| v.path().is_ident("doc"))
        .last()
    else {
        return Error::new_spanned(data, "Function must already have documentation!")
            .into_compile_error()
            .into();
    };

    edit_doc(doc_elm, |doc| format!("{doc}{example}"));
    quote!(#data).into()
}
