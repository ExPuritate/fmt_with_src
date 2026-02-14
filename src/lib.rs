#![feature(const_trait_impl)]

use std::fmt::{Debug, Display, Formatter};

pub use proc_macros::DebugWithSrc;

pub mod token_impl;

#[doc(hidden)]
pub struct SliceDbg<'a, T>(&'a [T], &'a str);
#[doc(hidden)]
pub struct OptionDbg<'a, T>(&'a Option<T>, &'a str);
pub struct BlankDbg<'a, T>(pub &'a T);

impl<'b, T: Debug> DebugWithSrc for BlankDbg<'b, T> {
    type Debug<'a>
        = &'a T
    where
        Self: 'a;

    fn debug<'a>(&'a self, _: &'a str) -> Self::Debug<'a> {
        self.0
    }
}

impl<'a, T: DebugWithSrc> Debug for OptionDbg<'a, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.0.as_ref() {
            None => f.write_str("None"),
            Some(a) => a.debug(self.1).fmt(f),
        }
    }
}

impl<'a, T: DebugWithSrc> Debug for SliceDbg<'a, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.0.iter().map(|x| x.debug(self.1)))
            .finish()
    }
}

impl<T: DebugWithSrc + 'static> DebugWithSrc for Vec<T> {
    type Debug<'a> = SliceDbg<'a, T>;
    fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
        SliceDbg(self, src)
    }
}

impl<T: DebugWithSrc + 'static> DebugWithSrc for [T] {
    type Debug<'a> = SliceDbg<'a, T>;
    fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
        SliceDbg(self, src)
    }
}

impl<T: DebugWithSrc + 'static> DebugWithSrc for Option<T> {
    type Debug<'a> = OptionDbg<'a, T>;

    fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
        OptionDbg(self, src)
    }
}

impl<T: DebugWithSrc> DebugWithSrc for Box<T> {
    type Debug<'a>
        = T::Debug<'a>
    where
        Self: 'a;

    fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
        (**self).debug(src)
    }
}

pub trait DebugWithSrc {
    type Debug<'a>: Debug
    where
        Self: 'a;
    fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a>;
}

macro_rules! tuple_dbg_with_src {
    () => {};
    ($first:ident) => {
        #[doc(hidden)]
        mod __ {
            #[doc(hidden)]
            pub struct Dbg<'a, T>(&'a T, &'a str);

            impl<'a, T: $crate::DebugWithSrc> ::std::fmt::Debug for Dbg<'a, T> {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    f.debug_tuple("").field(&self.0.debug(self.1)).finish()
                }
            }

            impl<$first: $crate::DebugWithSrc> $crate::DebugWithSrc for ($first,) {
                type Debug<'a>
                    = Dbg<'a, $first>
                where
                    $first: 'a;
                fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
                    Dbg(&self.0, src)
                }
            }
        }
    };
    ($first:ident $($idents:ident)+) => {
        #[doc(hidden)]
        mod __ {
            #[doc(hidden)]
            pub struct Dbg<'a, $first $(,$idents)* > {
                ______: &'a str,
                $first: &'a $first,
                $(
                    $idents: &'a $idents,
                )+
            }

            impl<'a, $first: $crate::DebugWithSrc $(,$idents: $crate::DebugWithSrc)* > ::std::fmt::Debug for Dbg<'a, $first $(,$idents)* > {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    f.debug_tuple("")
                        .field(
                            &self.$first.debug(self.______)
                        )
                        $(
                            .field(
                                &self.$idents.debug(self.______)
                            )
                        )+
                        .finish()
                }
            }

            impl<
                $first: $crate::DebugWithSrc
                $(,$idents: $crate::DebugWithSrc)*
            > $crate::DebugWithSrc
            for ($first $(,$idents)*) {
                type Debug<'a>
                    = Dbg<'a, $first $(,$idents)+ >
                where
                    $first: 'a,
                    $(
                        $idents: 'a,
                    )+;
                fn debug<'a>(&'a self, src: &'a str) -> Self::Debug<'a> {
                    let ($first $(,$idents)+) = self;
                    Dbg {
                        ______: src,
                        $first,
                        $($idents,)+
                    }
                }
            }

            tuple_dbg_with_src!($($idents)+);
        }
    };
}

#[doc(hidden)]
mod __tuple {
    tuple_dbg_with_src! {
        _1 _2 _3 _4 _5 _6 _7 _8 _9 _10
    }
}

pub trait DisplayWithSrc {
    type Display<'a>: Display
    where
        Self: 'a;
    fn display<'a>(&'a self, src: &'a str) -> Self::Display<'a>;
}
