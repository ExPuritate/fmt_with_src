use proc_macro_crate::FoundCrate;
use proc_macro2::Span;
use syn::{Attribute, Ident};

pub(crate) fn get_crate_name_of(name: &str, span: Span) -> Ident {
    let Ok(crate_name) = proc_macro_crate::crate_name(name) else {
        return Ident::new(name, span);
    };
    match crate_name {
        FoundCrate::Itself => Ident::new("crate", Span::call_site()),
        FoundCrate::Name(name) => Ident::new(&name, span),
    }
}

pub(crate) fn filter_attributes(mut attr: Vec<Attribute>, s: &str) -> Vec<Attribute> {
    attr.retain(|x| x.path().get_ident().is_some_and(|x| x == s));

    attr
}
