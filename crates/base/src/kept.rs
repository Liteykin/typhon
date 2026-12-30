//! Which parts of a program give their items one by one to nobody in particular, because something
//! keeps them. Only the checker sees that, and the parser has to know it when it reads the program
//! again.

/// One of these parts, or one of the calls inside of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Kept {
    /// Where the call starts, or the first variable of a generator expression.
    pub at: u32,
    pub what: Part,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    /// A generator expression that has to be an object.
    Generator,
    /// A call that has to give an object. It ends at `hi`.
    Object { hi: u32 },
    /// It goes over its arguments together with the loop. This says what happens to each when it is
    /// called. Those that are left are like the last one.
    Call(Vec<Early>),
    /// An argument that a function of the library wants as an object that gives its items. It ends
    /// at `hi`.
    Items { hi: u32 },
    /// Nothing in particular, but the program needs the class that such objects have.
    Class,
}

/// What Python does with an argument before somebody wants the first item.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Early {
    /// It computes the value.
    Value,
    /// It also calls `iter` with it.
    Iter,
    /// It goes over all of it.
    All,
    /// Nothing that anybody can see.
    Nothing,
}
