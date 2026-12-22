use syn::{Attribute, Expr, Lit, Meta, parse_quote};

/// Utility function to take an attribute and edit the documentation as per the function.
pub(crate) fn edit_doc<F>(attr: &mut Attribute, modify: F)
where
    F: Fn(String) -> String,
{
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

    let new = modify(doc.value());
    *attr = parse_quote!(#[doc = #new]);
}
