//! What a program tells the system when it changes to another stack: the upper end, how far down
//! there is memory, and how far down it is reserved. The functions of the system that need much of
//! the stack look at these numbers.

/// Assembly that saves what the system knows about the stack.
#[cfg(target_arch = "x86_64")]
macro_rules! save_limits {
    () => {
        "push qword ptr gs:[0x8]\npush qword ptr gs:[0x10]\npush qword ptr gs:[0x1478]"
    };
}

/// Assembly that tells the system about another stack, whose ends are in these registers.
#[cfg(target_arch = "x86_64")]
macro_rules! set_limits {
    ($top:literal, $end:literal) => {
        concat!(
            "mov qword ptr gs:[0x8], ",
            $top,
            "\nmov qword ptr gs:[0x10], ",
            $end,
            "\nmov qword ptr gs:[0x1478], ",
            $end
        )
    };
}

/// Assembly that takes back both, at the same place on the stack.
#[cfg(target_arch = "x86_64")]
macro_rules! restore_limits {
    () => {
        "pop qword ptr gs:[0x1478]\npop qword ptr gs:[0x10]\npop qword ptr gs:[0x8]"
    };
}

#[cfg(target_arch = "aarch64")]
macro_rules! save_limits {
    () => {
        "ldp x9, x10, [x18, #0x8]\nldr x11, [x18, #0x1478]\nstp x9, x10, [sp, #-32]!\nstr x11, [sp, #16]"
    };
}

#[cfg(target_arch = "aarch64")]
macro_rules! set_limits {
    ($top:literal, $end:literal) => {
        concat!("stp ", $top, ", ", $end, ", [x18, #0x8]\nstr ", $end, ", [x18, #0x1478]")
    };
}

#[cfg(target_arch = "aarch64")]
macro_rules! restore_limits {
    () => {
        "ldr x11, [sp, #16]\nldp x9, x10, [sp], #32\nstp x9, x10, [x18, #0x8]\nstr x11, [x18, #0x1478]"
    };
}

pub(crate) use {restore_limits, save_limits, set_limits};
