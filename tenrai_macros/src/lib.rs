//! Extended macros for when macros aren't enough

use proc_macro::TokenStream;

use crate::doc::struct_docs as internal_struct_docs;
mod doc;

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
