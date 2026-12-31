//! What a program tells the system when it changes to another stack. Here, that is nothing.

/// Assembly that saves what the system knows about the stack.
macro_rules! save_limits {
    () => {
        ""
    };
}

/// Assembly that tells the system about another stack, whose ends are in these registers.
macro_rules! set_limits {
    ($top:literal, $end:literal) => {
        ""
    };
}

/// Assembly that takes back both, at the same place on the stack.
macro_rules! restore_limits {
    () => {
        ""
    };
}

pub(crate) use {restore_limits, save_limits, set_limits};
