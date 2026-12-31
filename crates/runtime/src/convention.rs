//! How compiled code and the runtime call each other.
//!
//! This only depends on the processor. On x86-64, Windows has a convention of its own, but compiled
//! code uses that of the other systems there too. So it looks the same everywhere.

/// Declares functions that compiled code calls. Their `extern fn` has its convention.
#[cfg(target_arch = "x86_64")]
macro_rules! compiled {
    ($($functions:tt)*) => { $crate::convention::declare! { "sysv64" $($functions)* } };
}

#[cfg(not(target_arch = "x86_64"))]
macro_rules! compiled {
    ($($functions:tt)*) => { $crate::convention::declare! { "C" $($functions)* } };
}

macro_rules! declare {
    ($convention:literal) => {};
    (
        $convention:literal $(#[$about:meta])* $see:vis unsafe extern
        fn $name:ident($($parameters:tt)*) $(-> $result:ty)? $body:block $($others:tt)*
    ) => {
        $(#[$about])*
        $see unsafe extern $convention fn $name($($parameters)*) $(-> $result)? $body
        $crate::convention::declare! { $convention $($others)* }
    };
    (
        $convention:literal $(#[$about:meta])* $see:vis extern
        fn $name:ident($($parameters:tt)*) $(-> $result:ty)? $body:block $($others:tt)*
    ) => {
        $(#[$about])*
        $see extern $convention fn $name($($parameters)*) $(-> $result)? $body
        $crate::convention::declare! { $convention $($others)* }
    };
}

pub(crate) use {compiled, declare};
