use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{
    Attribute, DataEnum, DataStruct, DeriveInput, Error, Generics, Ident, Type, Visibility,
    spanned::Spanned,
};

use crate::utils::{filter_attributes, get_crate_name_of};

pub fn _impl(
    DeriveInput {
        attrs,
        vis,
        ident,
        generics,
        data,
    }: DeriveInput,
) -> syn::Result<TokenStream> {
    match data {
        syn::Data::Struct(data) => impl_struct(attrs, vis, ident, generics, data),
        syn::Data::Enum(data) => impl_enum(attrs, vis, ident, generics, data),
        syn::Data::Union(_) => Err(Error::new(ident.span(), "Unions are not supported")),
    }
}

pub fn impl_enum(
    _attrs: Vec<Attribute>,
    _vis: Visibility,
    ident: Ident,
    generics: Generics,
    data: DataEnum,
) -> syn::Result<TokenStream> {
    let debug_ident = Ident::new(&format!("{ident}Dbg"), ident.span());
    let crate_name = get_crate_name_of(CRATE_NAME_STR, Span::call_site());

    let mut debug_variants = Vec::new();
    let mut debug_idents = Vec::new();
    let mut match_debug_variants = Vec::new();
    let mut debug_fields = Vec::new();
    let mut debug_fields_init = Vec::new();

    let (i_generics, t_generics, where_clause) = generics.split_for_impl();
    let extra_generics = generics.type_params();
    let mut debugs = Vec::new();
    let mut debug_continues = Vec::new();

    for v in &data.variants {
        debug_idents.push(v.ident.clone());
        let i = &v.ident;
        match &v.fields {
            syn::Fields::Named(fields) => {
                debugs.push(quote!(f.debug_struct(&format!(
                    "{}::{}",
                    stringify!(#ident),
                    stringify!(#i)
                ))));
                let mut req_box = Vec::new();
                let (f_idents, f_types) = fields
                    .named
                    .iter()
                    .map(|x| {
                        (x.ident.as_ref().unwrap().clone(), {
                            let attr = filter_attributes(x.attrs.clone(), "require_box");
                            let ty = &x.ty;
                            if !attr.is_empty() {
                                req_box.push(true);
                                syn::parse2::<Type>(quote! {
                                    ::std::boxed::Box::<<#ty as #crate_name::DebugWithSrc>::Debug<'a>>
                                })
                            .unwrap()
                            } else {
                                req_box.push(false);
                                syn::parse2(quote! {
                                    <#ty as #crate_name::DebugWithSrc>::Debug<'a>
                                })
                                .unwrap()
                            }
                        })
                    })
                    .unzip::<_, _, Vec<_>, Vec<_>>();
                debug_continues.push(quote!(
                    #(.field(stringify!(#f_idents), #f_idents))*.finish()
                ));

                debug_variants.push(quote! {
                    #i {
                        #(
                            #f_idents: #f_types,
                        )*
                    }
                });
                match_debug_variants.push(quote! {
                    {
                        #(
                            #f_idents,
                        )*
                    }
                });
                debug_fields_init.push(
                    f_idents
                        .iter()
                        .zip(req_box)
                        .map(|(fi, req_box)| {
                            if req_box {
                                quote! {let #fi = Box::new(#fi.debug(src));}
                            } else {
                                quote! {let #fi = #fi.debug(src);}
                            }
                        })
                        .collect::<Vec<_>>(),
                );
                debug_fields.push(f_idents);
            }
            syn::Fields::Unnamed(fields) => {
                debugs.push(quote!(f.debug_tuple(&format!(
                    "{}::{}",
                    stringify!(#ident),
                    stringify!(#i)
                ))));
                let mut req_box = Vec::new();
                let f_types = fields.unnamed.iter().map(|x| {
                    let attr = filter_attributes(x.attrs.clone(), "require_box");
                    let ty = &x.ty;
                    if !attr.is_empty() {
                        req_box.push(true);
                        syn::parse2::<Type>(quote! {
                            ::std::boxed::Box::<<#ty as #crate_name::DebugWithSrc>::Debug<'a>>
                        })
                        .unwrap()
                    } else {
                        req_box.push(false);
                        syn::parse2(quote! {
                            <#ty as #crate_name::DebugWithSrc>::Debug<'a>
                        })
                        .unwrap()
                    }
                });
                let idents: Vec<_> = (0..fields.unnamed.len())
                    .map(|x| Ident::new(&format!("_{x}"), fields.span()))
                    .collect();
                debug_continues.push(quote!(#(.field(#idents))*.finish()));

                debug_variants.push(quote! {
                    #i (#(#f_types,)*)
                });

                match_debug_variants.push(quote! {
                    (#(#idents),*)
                });
                debug_fields_init.push(
                    idents
                        .iter()
                        .zip(req_box)
                        .map(|(fi, req_box)| {
                            if req_box {
                                quote! {let #fi = Box::new(#fi.debug(src));}
                            } else {
                                quote! {let #fi = #fi.debug(src);}
                            }
                        })
                        .collect(),
                );
                debug_fields.push(idents);
            }
            syn::Fields::Unit => {
                debugs.push(quote!(f.write_fmt(format_args!(
                    "{}::{}",
                    stringify!(#ident),
                    stringify!(#i)
                ))));
                debug_continues.push(quote!());
                debug_fields_init.push(Vec::new());
                debug_variants.push(i.to_token_stream());
                match_debug_variants.push(quote!());
                debug_fields.push(vec![]);
            }
        }
    }

    let define_dbg = {
        let extra_generics = generics.type_params();
        quote! {
            #[doc(hidden)]
            pub enum #debug_ident<'a #(,#extra_generics)* >
            #where_clause {
                #(#debug_variants,)*
                __Phantom(std::marker::PhantomData<&'a ()>),
            }
        }
    };

    let impl_dbg = {
        let extra_generics = generics.type_params();
        quote! {
            impl<'a #(,#extra_generics)* > ::std::fmt::Debug for #debug_ident<'a>
            #where_clause {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    use ::std::fmt::Debug as _;
                    match self {
                        #(
                            Self::#debug_idents #match_debug_variants => {
                                #debugs
                                #debug_continues
                                ?;

                                Ok(())
                            }
                        )*

                        Self::__Phantom(_) => unreachable!(),
                    }
                }
            }
        }
    };

    Ok(quote! {
        const _: () = {
            #define_dbg
            #impl_dbg

            impl #i_generics #crate_name::DebugWithSrc for #ident #t_generics #where_clause {
                type Debug<'a> = #debug_ident<'a #(,#extra_generics)* >;

                fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
                    match self {
                        #(
                            Self::#debug_idents #match_debug_variants => {
                                #(
                                    #debug_fields_init
                                )*
                                Self::Debug::#debug_idents #match_debug_variants
                            }
                        )*
                    }
                }
            }
        };
    })
}

static CRATE_NAME_STR: &str = "pura_lingua_compiler4pura_lingua_fmt_with_src";

pub fn impl_struct(
    _attrs: Vec<Attribute>,
    _vis: Visibility,
    ident: Ident,
    generics: Generics,
    data: DataStruct,
) -> syn::Result<TokenStream> {
    let debug_ident = Ident::new(&format!("{ident}Dbg"), ident.span());
    let crate_name = get_crate_name_of(CRATE_NAME_STR, Span::call_site());

    let mut debug_variants = TokenStream::new();
    let mut match_debug_variants = TokenStream::new();
    let match_variants;
    let mut debug_fields_init = Vec::new();

    let (i_generics, t_generics, where_clause) = generics.split_for_impl();
    let extra_generics = generics.type_params();
    let debugs;
    let debug_continues;

    match &data.fields {
        syn::Fields::Named(fields) => {
            debugs = quote!(f.debug_struct(stringify!(#ident)));
            let mut req_box = Vec::new();
            let (f_idents, f_types) = fields
                .named
                .iter()
                .map(|x| {
                    (x.ident.as_ref().unwrap().clone(), {
                        let attr = filter_attributes(x.attrs.clone(), "require_box");
                        let ty = &x.ty;
                        if !attr.is_empty() {
                            req_box.push(true);
                            syn::parse2::<Type>(quote! {
                                ::std::boxed::Box::<<#ty as #crate_name::DebugWithSrc>::Debug<'a>>
                            })
                            .unwrap()
                        } else {
                            req_box.push(false);
                            syn::parse2(quote! {
                                <#ty as #crate_name::DebugWithSrc>::Debug<'a>
                            })
                            .unwrap()
                        }
                    })
                })
                .unzip::<_, _, Vec<_>, Vec<_>>();

            debug_continues = quote!(
                #(.field(stringify!(#f_idents), #f_idents))* .finish()
            );

            debug_variants = quote! {
                {
                    #(
                        #f_idents: #f_types,
                    )*
                    _phantom: std::marker::PhantomData<&'a ()>,
                }
            };
            match_variants = quote! {
                {
                    #(
                        #f_idents,
                    )*
                }
            };
            match_debug_variants = quote! {
                {
                    #(
                        #f_idents,
                    )*
                    _phantom: std::marker::PhantomData,
                }
            };
            debug_fields_init = f_idents
                .iter()
                .zip(req_box)
                .map(|(fi, req_box)| {
                    if req_box {
                        quote! {let #fi = Box::new(#fi.debug(src));}
                    } else {
                        quote! {let #fi = #fi.debug(src);}
                    }
                })
                .collect();
        }
        syn::Fields::Unnamed(fields) => {
            debugs = quote!(f.debug_tuple(stringify!(#ident)));
            let mut req_box = Vec::new();
            let f_types = fields.unnamed.iter().map(|x| {
                let attr = filter_attributes(x.attrs.clone(), "require_box");
                let ty = &x.ty;
                if !attr.is_empty() {
                    req_box.push(true);
                    syn::parse2::<Type>(quote! {
                        ::std::boxed::Box::<<#ty as #crate_name::DebugWithSrc>::Debug<'a>>
                    })
                    .unwrap()
                } else {
                    req_box.push(false);
                    syn::parse2(quote! {
                        <#ty as #crate_name::DebugWithSrc>::Debug<'a>
                    })
                    .unwrap()
                }
            });
            let idents: Vec<_> = (0..fields.unnamed.len())
                .map(|x| Ident::new(&format!("_{x}"), fields.span()))
                .collect();
            debug_continues = quote!(
                #(.field(#idents))*.finish()
            );

            debug_variants = quote! {
                (#(#f_types,)* std::marker::PhantomData<&'a ()>)
            };

            match_variants = quote! {
                (#(#idents,)*)
            };
            match_debug_variants = quote! {
                (#(#idents,)* std::marker::PhantomData)
            };
            debug_fields_init = idents
                .iter()
                .zip(req_box)
                .map(|(fi, req_box)| {
                    if req_box {
                        quote! {let #fi = Box::new(#fi.debug(src));}
                    } else {
                        quote! {let #fi = #fi.debug(src);}
                    }
                })
                .collect();
        }
        syn::Fields::Unit => {
            debugs = quote!(f.write_str(stringify!(#ident)));
            debug_continues = TokenStream::new();

            match_variants = TokenStream::new();
        }
    }

    let define_dbg = {
        let extra_generics = generics.type_params();
        quote! {
            #[doc(hidden)]
            pub struct #debug_ident<'a #(,#extra_generics)* >
            #where_clause #debug_variants
        }
    };

    let impl_dbg = {
        let extra_generics = generics.type_params();
        quote! {
            #[automatically_derived]
            impl<'a #(,#extra_generics)* > ::std::fmt::Debug for #debug_ident<'a>
            #where_clause {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    use ::std::fmt::Debug as _;
                    let Self #match_debug_variants = self;
                    #debugs
                    #debug_continues
                    ?;

                    Ok(())
                }
            }
        }
    };

    Ok(quote! {
        #[allow(nonstandard_style)]
        const _: () = {
            #define_dbg
            #impl_dbg

            #[automatically_derived]
            impl #i_generics #crate_name::DebugWithSrc for #ident #t_generics #where_clause {
                type Debug<'a> = #debug_ident<'a #(,#extra_generics)* >;

                fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
                    use ::std::fmt::Debug as _;
                    let Self #match_variants = self;
                    #(
                        #debug_fields_init
                    )*

                    Self::Debug #match_debug_variants
                }
            }
        };
    })
}
