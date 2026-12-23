use crate::utils::edit_doc;
use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Attribute, Error, Expr, FnArg, Ident, Item, ItemFn, LitStr, Token, Type, parse_macro_input,
    parse_quote, punctuated::Punctuated,
};
fn replace_attrs(attrs: &mut [Attribute], name: &str) {
    for attr in attrs {
        edit_doc(attr, |doc| doc.replace("{{STRUCT}}", name))
    }
}

pub(crate) fn struct_docs(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut item = parse_macro_input!(input as Item);

    // get the name provided by the argument or just default to struct name.
    let name = match args.is_empty() {
        true => match &item {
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
        },
        false => {
            let ident = parse_macro_input!(args as Ident);
            ident.to_string()
        }
    };

    // Update the attributes on the related methods and sub methods and sub whatever.
    match &mut item {
        Item::Struct(item_struct) => {
            replace_attrs(&mut item_struct.attrs, &name);
            for field in &mut item_struct.fields {
                replace_attrs(&mut field.attrs, &name);
            }
        }
        Item::Impl(item_impl) => {
            replace_attrs(&mut item_impl.attrs, &name);
            for impl_item in &mut item_impl.items {
                match impl_item {
                    syn::ImplItem::Fn(item_fn) => {
                        replace_attrs(&mut item_fn.attrs, &name);
                    }
                    syn::ImplItem::Const(item_const) => {
                        replace_attrs(&mut item_const.attrs, &name);
                    }
                    syn::ImplItem::Type(item_type) => {
                        replace_attrs(&mut item_type.attrs, &name);
                    }
                    _ => {}
                }
            }
        }
        Item::Trait(item_trait) => {
            replace_attrs(&mut item_trait.attrs, &name);
            for method in &mut item_trait.items {
                match method {
                    syn::TraitItem::Const(trait_item_const) => {
                        replace_attrs(&mut trait_item_const.attrs, &name);
                    }
                    syn::TraitItem::Fn(trait_item_fn) => {
                        replace_attrs(&mut trait_item_fn.attrs, &name);
                    }
                    syn::TraitItem::Type(trait_item_type) => {
                        replace_attrs(&mut trait_item_type.attrs, &name);
                    }
                    _ => {}
                }
            }
        }
        _ => unreachable!(),
    }

    quote!(#item).into()
}

fn make_example(data: &ItemFn, data_arg: Expr, value_arg: Expr, server_key: bool) -> String {
    // parse as much information from the function as possible.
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
                        // queries need to be added separately so they can be fetched later.
                        // without this, the doc tests get really annoyed.
                        let path = &type_path.path;
                        queries.push(quote::quote! { #path });
                    }
                    arg_data.push(quote::quote! { #ty::default() })
                }
            },
            _ => {}
        }
    }

    // parse the fetched data into our custom example
    let mut query_data = match queries.is_empty() {
        true => quote::quote! { use tenrai::TenraiAPI; },
        false => quote::quote! {
        use tenrai::{
            TenraiAPI,
            schemas::query::{
                #(#queries),*
            }
        };
        },
    };
    if queries.iter().any(|q| q.to_string().contains("Season")) {
        query_data = quote::quote! {
            #query_data
            use tenrai::schemas::common::Season;
        }
    }

    let result = ty.to_token_stream().to_string().to_lowercase();
    let page_data = result
        .contains("paginator")
        .then(|| quote::quote! { first().unwrap(). })
        .unwrap_or_default();
    let vec_data = result
        .contains("vec")
        .then(|| quote::quote! { first().unwrap(). })
        .unwrap_or_default();
    let assert_data = match value_arg.to_token_stream().to_string().as_str() {
        "matches" => {
            quote::quote! { assert!(matches!(data.data, #data_arg)); }
        }
        "overwrite" => quote::quote! { assert!(data.data.#page_data #vec_data #data_arg);},
        "len" => quote::quote! { assert!(data.data.len() > #data_arg); },
        _ => {
            quote::quote! { assert_eq!(data.data.#page_data #vec_data #data_arg, #value_arg); }
        }
    };
    let example_key = match server_key {
        true => quote::quote! { Some("YOUR_SECRET_TOKEN".to_string()) },
        false => quote::quote! { None },
    };

    let function = syn::parse2(quote::quote! {
    #query_data

    pub async fn fetch() {
        let client = TenraiAPI::new(#example_key);
        let data = client
            .#name(#(#arg_data),*)
            .await
            .expect("Failed to fetch data from API");
        #assert_data
    }
    });

    // Extra formatting so we get errors.
    // In theory, errors shouldn't happen, but it's nice debug.
    let formatted = match function {
        Ok(v) => prettyplease::unparse(&v),
        Err(e) => e.to_string(),
    };
    format!(
        "\n# Example\n```{}\n{formatted}\n```",
        server_key.then(|| "no_run").unwrap_or_default()
    )
}

pub(crate) fn example_docs(args: TokenStream, input: TokenStream) -> TokenStream {
    // get the argument information, aka the data to finish the assert
    let args = parse_macro_input!(
        args with Punctuated::<LitStr, Token![,]>::parse_terminated
    );
    if args.len() < 2 {
        return Error::new_spanned(
            args,
            "`example_docs` requires at least two args. `Data` and `value`",
        )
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
    let key = if let Some(sk) = args.get(2) {
        match syn::parse_str::<Expr>(&sk.value()) {
            Ok(v) => Some(v),
            Err(e) => return Error::new_spanned(&args[1], e).into_compile_error().into(),
        }
    } else {
        None
    };
    let server_key = key.is_some_and(|v| v.to_token_stream().to_string().contains("sk"));

    let mut data = parse_macro_input!(input as ItemFn);

    // make the example as we can't mut borrow data for adding documentation.
    let example = make_example(&data, data_arg, value_arg, server_key);

    data.attrs.push(parse_quote!(
        #[doc = #example]
    ));
    quote!(#data).into()
}
