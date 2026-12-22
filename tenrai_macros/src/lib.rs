//! Extended macros for when macros aren't enough

use proc_macro::TokenStream;

use crate::doc::{example_docs as internal_example_docs, struct_docs as internal_struct_docs};
mod doc;
mod utils;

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
    internal_struct_docs(args, input)
}

/// Proc-macro designed to add examples to functions.
///
/// This is useful to make sure all examples are the same.
///
/// # Arguments
/// Each function requires two arguments, a `Data` and a `Value`.
///
/// - `Data` continues off the result of the function (first element, or as a whole).
/// - `Value` is the other side of [`assert_eq!`](assert_eq)
///
/// If `value` == `overwrite`, then [`assert!`](assert) will be used instead.
///
/// # Documentation
/// For this macro to work, documentation must already be on the function itself. Anything generated will be after the last documentation comment or `#[doc]`
///
/// # Assumptions
/// This macro makes a lot of assumptions, and shouldn't be used outside of the [tenrai](https://docs.rs/tenrai/) wrapper.
#[proc_macro_attribute]
pub fn example_docs(args: TokenStream, input: TokenStream) -> TokenStream {
    internal_example_docs(args, input)
}
