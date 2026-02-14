#![feature(decl_macro)]

mod debug_with_src;
mod utils;

/// # Examples
/// ```rust,ignore
/// generate! {}
/// ```
macro generate(
    $($(#[$meta:meta])*
    ($($attr:ident),* $(,)?)
    $name:ident -> ($t:ty)$i:ident;)*
) {$(
    #[proc_macro_derive($name, attributes($($attr,)*))]
    #[allow(nonstandard_style)]
    $(#[$meta])*
    pub fn $name(ts: proc_macro::TokenStream) -> proc_macro::TokenStream {
        let inp = ::syn::parse_macro_input!(ts as $t);
        match $i::_impl(inp) {
            Ok(x) => x.into(),
            Err(e) => e.to_compile_error().into(),
        }
    }
)*}

generate! {
    (require_box)DebugWithSrc -> (syn::DeriveInput)debug_with_src;
}
