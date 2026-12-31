//! Functions of the system that few programs call.
//!
//! macOS looks up everything that a file names before it starts it, and each name takes as long as fifty
//! thousand instructions. A finished program only names what it calls, but `typhon` has the whole runtime.
//! So there, these functions are looked up when a program first calls them.

#[cfg(all(target_os = "macos", not(standalone)))]
use core::{
    ffi::{CStr, c_char, c_void},
    ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

/// Declares functions like an `extern` block. Either all of them are `safe`, or none is.
macro_rules! late {
    ($(#![$whole:meta])* $($(#[$about:meta])* $see:vis safe
        fn $name:ident($($value:ident: $kind:ty),* $(,)?) $(-> $result:ty)?;)*
    ) => {
        #[cfg(not(all(target_os = "macos", not(standalone))))]
        $(#[$whole])*
        unsafe extern "C" {
            $($(#[$about])* $see safe fn $name($($value: $kind),*) $(-> $result)?;)*
        }
        $(
            $(#[$about])*
            #[cfg(all(target_os = "macos", not(standalone)))]
            #[inline]
            $see fn $name($($value: $kind),*) $(-> $result)? {
                // SAFETY: whoever declares it says that all arguments are fine.
                unsafe { $crate::late::call!($name($($value: $kind),*) $(-> $result)?) }
            }
        )*
    };
    ($($(#[$about:meta])* $see:vis
        fn $name:ident($($value:ident: $kind:ty),* $(,)?) $(-> $result:ty)?;)*
    ) => {
        #[cfg(not(all(target_os = "macos", not(standalone))))]
        unsafe extern "C" {
            $($(#[$about])* $see fn $name($($value: $kind),*) $(-> $result)?;)*
        }
        $(
            $(#[$about])*
            #[cfg(all(target_os = "macos", not(standalone)))]
            #[inline]
            $see unsafe fn $name($($value: $kind),*) $(-> $result)? {
                // SAFETY: the caller promises what this function of C needs.
                unsafe { $crate::late::call!($name($($value: $kind),*) $(-> $result)?) }
            }
        )*
    };
}

/// Calls a function of C, which is looked up the first time.
#[cfg(all(target_os = "macos", not(standalone)))]
macro_rules! call {
    ($name:ident($($value:ident: $kind:ty),*) $(-> $result:ty)?) => {{
        static FOUND: $crate::late::Found = $crate::late::Found::new();
        let found = FOUND.get(concat!(stringify!($name), "\0"));
        core::mem::transmute::<*mut core::ffi::c_void, unsafe extern "C" fn($($kind),*) $(-> $result)?>(found)($($value),*)
    }};
}

/// Where a function is, once somebody has asked.
#[cfg(all(target_os = "macos", not(standalone)))]
pub struct Found(AtomicPtr<c_void>);

#[cfg(all(target_os = "macos", not(standalone)))]
impl Found {
    pub const fn new() -> Found {
        Found(AtomicPtr::new(ptr::null_mut()))
    }

    /// The address of the function with this name, which ends with a zero.
    #[inline]
    pub fn get(&self, name: &'static str) -> *mut c_void {
        let found = self.0.load(Ordering::Relaxed);
        if found.is_null() { self.look_up(name) } else { found }
    }

    #[cold]
    #[inline(never)]
    fn look_up(&self, name: &'static str) -> *mut c_void {
        unsafe extern "C" {
            fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
        }
        /// All libraries that are loaded.
        const ALL: *mut c_void = ptr::without_provenance_mut(-2_isize as usize);
        let text = CStr::from_bytes_with_nul(name.as_bytes()).expect("only the last byte is a zero");
        // SAFETY: the name ends with a zero.
        let found = unsafe { dlsym(ALL, text.as_ptr()) };
        assert!(!found.is_null(), "this system has no `{name}`");
        self.0.store(found, Ordering::Relaxed);
        found
    }
}

#[cfg(all(target_os = "macos", not(standalone)))]
pub(crate) use call;
pub(crate) use late;
