//! `bytes` and `bytearray`: a tuple and a list of numbers below 256.
//!
//! Their methods are functions of the library, and so is what makes bytes of a text or of a
//! number. After the check, `data.find(part)` is a call like any other.

use crate::types::ListMethod;
use crate::walk::Checker;
use crate::{Kind, Ty, Types, Use};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, Expr, ExprId, Sym};

/// What becomes a call of a function in the library.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Outside {
    pub function: Sym,
    /// Whether the first argument is only the type, as in `bytes.fromhex(...)`.
    pub is_static: bool,
}

impl ListMethod {
    /// Those that a `bytearray` has too. The others are in the library.
    pub fn of_bytes(name: &str) -> Option<ListMethod> {
        use ListMethod::*;
        ListMethod::named(name).filter(|method| !matches!(method, Count | Index | Sort))
    }
}

/// The methods of built-in types that make a new value out of nothing but their arguments.
fn belongs_to_type(name: &str) -> bool {
    matches!(name, "maketrans" | "from_bytes" | "fromhex" | "from_number")
}

impl Checker<'_, '_> {
    /// The function of the library that is a method of a built-in type.
    pub(crate) fn method_outside(&self, of: Builtin, name: &str) -> Option<u32> {
        let tree = self.tree;
        let is_it = |&&(owner, method): &&(Builtin, Sym)| owner == of && tree.symbols.name(method) == name;
        // Those of a `bytearray` that aren't there are the ones of `bytes`.
        let found = tree.methods.iter().find(is_it).map(|method| method.1);
        match (found, of) {
            (Some(method), _) => match self.out.scope.get(method) {
                Use::Function(function) => Some(function),
                _ => None,
            },
            (None, Builtin::ByteArray) => self.method_outside(Builtin::Bytes, name),
            _ => None,
        }
    }

    /// Whether `bytes` or `bytearray` has a method that works on the value itself.
    pub(crate) fn has_bytes_method(&self, kind: Kind, name: &str) -> bool {
        let is_own = kind == Kind::ByteArray && ListMethod::of_bytes(name).is_some();
        is_own || self.has_method_outside(Builtin::Bytes, name)
    }

    /// The same for a type whose methods are all in the library.
    pub(crate) fn has_method_outside(&self, of: Builtin, name: &str) -> bool {
        !belongs_to_type(name) && self.method_outside(of, name).is_some()
    }

    /// `text.maketrans("a", "b")`: whether a method doesn't care about the value it is called on.
    /// Nobody computes that value then.
    pub(crate) fn is_static_outside(&mut self, object: ExprId, name: &str) -> bool {
        let is_static = belongs_to_type(name);
        let has_effects = !matches!(self.tree[object], Expr::Name(_) | Expr::Str(_) | Expr::Bytes(_) | Expr::Int(_));
        if is_static && has_effects {
            let what = format!("calling `{name}` on a computed value is");
            let problem = Diagnostic::unsupported(&what, self.tree.span(object));
            self.report(problem.help("call it on the type, as in `str.maketrans(...)`"));
        }
        is_static
    }

    /// `object.name(...)`, or `type.name(...)`, for a method that is in the library.
    pub(crate) fn call_outside(&mut self, id: ExprId, function: u32, args: &[Arg], is_static: bool) -> Ty {
        let args = &args[is_static as usize..];
        args.iter().for_each(|arg| self.wants_bytes_of_view(arg.value));
        self.numbers_for(function, args, 0);
        let mut function = self.version(id, function, args);
        if self.tree.functions[function as usize].generic.is_some() {
            if self.has_versions(function) && self.are_vague(args) {
                return Ty::Unknown;
            }
            match self.generic_function(id, function, args, 0) {
                Ok(found) => function = found,
                Err(ty) => return ty,
            }
        }
        let name = self.tree.functions[function as usize].name.sym;
        self.out.outside.insert(id, Outside { function: name, is_static });
        self.call_known(id, function, args)
    }

    /// `data.name(...)`
    pub(crate) fn bytes_method(&mut self, id: ExprId, ty: Ty, name: Sym, args: &[Arg]) -> Ty {
        let (object, text) = (args[0].value, self.tree.symbols.name(name));
        let kind = self.out.known.kind(ty).unwrap_or(Kind::Bytes);
        if kind == Kind::ByteArray
            && let Some(method) = ListMethod::of_bytes(text)
        {
            return self.list_method(id, method, ty, &args[1..]);
        }
        let builtin = if kind == Kind::Bytes { Builtin::Bytes } else { Builtin::ByteArray };
        match self.method_outside(builtin, text) {
            Some(function) => {
                let is_static = self.is_static_outside(object, text);
                self.call_outside(id, function, args, is_static)
            }
            None => {
                self.no_attribute(object, name, ty);
                args[1..].iter().for_each(|arg| _ = self.value(arg.value));
                Ty::Unknown
            }
        }
    }

    /// `bytes(...)` and `bytearray(...)`
    pub(crate) fn make_bytes(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Ty {
        let kind = if builtin == Builtin::Bytes { Kind::Bytes } else { Kind::ByteArray };
        let ty = self.out.known.sequence_of(Ty::Int, kind);
        let [Arg { value, name: None }] = *args else {
            if !args.is_empty() {
                // Only a text comes with something else.
                return self.new_bytes(id, builtin, args, ty);
            }
            return ty;
        };
        let found = self.out.types[value.index()];
        if self.out.known.is_view(found) {
            self.bytes_of_view(id, builtin);
            return ty;
        }
        if builtin == Builtin::Bytes && self.becomes_own_method(id, Sym::BYTES, found).is_some() {
            return ty;
        }
        let of_buffer = if builtin == Builtin::Bytes { "_bytes_of_buffer" } else { "_bytearray_of_buffer" };
        if self.out.known.special(found, Sym::BUFFER).is_some()
            && self.becomes_library_call(id, of_buffer, Source::VALUES).is_some()
        {
            return ty;
        }
        self.whole(value);
        match if let Ty::Each(_) = found { found } else { self.plain(value) } {
            Ty::Int | Ty::Bool => return self.new_bytes(id, builtin, args, ty),
            Ty::Str => {
                let title = "a text needs an encoding to become bytes";
                let problem = Diagnostic::new("E0205", title, self.tree.span(value), "");
                let end = self.tree.span(value).after();
                self.report(problem.fix("the usual one is", vec![(end, ", \"utf-8\"".into())]));
            }
            _ => {
                if let Ty::Empty(Kind::List | Kind::Tuple) = self.out.types[value.index()] {
                    self.settle_as_numbers(value);
                }
                let item = self.items(value);
                if !matches!(item, Ty::Int | Ty::Bool | Ty::Unknown) {
                    let title = format!("`{}` needs whole numbers, not {}", builtin.name(), self.a(item));
                    self.report(Diagnostic::new("E0201", title, self.tree.span(value), ""));
                }
            }
        }
        ty
    }

    fn new_bytes(&mut self, id: ExprId, builtin: Builtin, args: &[Arg], ty: Ty) -> Ty {
        if let Some(function) = self.method_outside(Builtin::Type, builtin.name()) {
            self.call_outside(id, function, args, false);
        }
        ty
    }

    /// Nothing in it says that these would be numbers.
    fn settle_as_numbers(&mut self, id: ExprId) {
        let numbers = self.out.known.list_of(Ty::Int);
        self.adopt(id, numbers);
    }

    /// `data % values`, which the library does.
    pub(crate) fn bytes_format(&mut self, id: ExprId, data: ExprId, values: ExprId) -> Ty {
        let ty = self.out.types[data.index()];
        let is_fixed = self.out.known.kind(ty) == Some(Kind::Bytes);
        let helper = if is_fixed { "_any_format_bytes" } else { "_any_format_bytearray" };
        if self.find_helper(helper).is_some() {
            return self.becomes_call(id, helper, Some(&[data, values]));
        }
        self.source.need_any();
        self.report(Diagnostic::unsupported("formatting bytes with `%` is", self.tree.span(id)));
        ty
    }

    /// Whether both sides of an operator can be bytes of any kind.
    pub(crate) fn are_bytes(&self, a: Ty, b: Ty) -> bool {
        let known: &Types = &self.out.known;
        known.has_bytes(a) && known.has_bytes(b)
    }
}
