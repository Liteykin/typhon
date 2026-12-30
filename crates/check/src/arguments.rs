//! The attributes that `argparse` gives the result of a parser, and their types.
//!
//! `add_argument("--count", type=int, default=3)` says that there is a `count`, and that it is an
//! `int`. All parsers of a program share these attributes, because nobody can say in general which
//! parser a result comes from. One that this parser doesn't have fails while running, as in
//! Python, and one that no parser has is found here.

use crate::by_name::{Named, What};
use crate::generics::Instances;
use crate::walk::Checker;
use crate::{Kind, Ty};
use std::borrow::Cow;
use std::collections::HashMap;
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Expr, ExprId, Item, Sym, Tree};

/// What an attribute can be apart from `None`, and whether it can't be `None`.
type Held = (Ty, bool);

#[derive(Default)]
pub(crate) struct Arguments {
    /// By their names, what the look before found out.
    known: HashMap<String, Held>,
    /// Whether two looks in a row found the same.
    is_settled: bool,
    /// All that this look found.
    found: HashMap<String, Vec<Ty>>,
    /// The properties for those that the program reads, with the ones that make them.
    made: HashMap<Sym, (u32, u32)>,
    wanted: Vec<Sym>,
    /// The places of more names among the texts, some of which no parser may have.
    wanted_texts: Vec<u32>,
    /// Those that the program sets, with the functions that do it.
    set: HashMap<Sym, Option<u32>>,
}

impl Arguments {
    /// Whether this method is the property for such an attribute.
    pub fn is_made(&self, name: Sym, function: u32) -> bool {
        self.made.get(&name).is_some_and(|made| made.0 == function)
    }

    /// Makes a property for each attribute that the program reads.
    pub fn apply(&mut self, tree: &mut Tree, instances: &mut Instances) {
        if !self.is_settled {
            return;
        }
        self.wanted.extend(self.made.keys());
        for &text in &self.wanted_texts {
            if let Cow::Borrowed(name) = tree.texts[text as usize] {
                self.wanted.push(tree.symbols.known(name));
            }
        }
        for sym in std::mem::take(&mut self.wanted) {
            let Some(&(ty, is_sure)) = self.known.get(tree.symbols.name(sym)) else { continue };
            let generic = generic_method(tree, if is_sure { "_sure" } else { "_kept" });
            let made = match self.made.get(&sym) {
                Some(&(made, of)) if of == generic => made,
                before => {
                    if let Some(&(before, _)) = before {
                        tree.functions[before as usize].name.sym = tree.symbols.fresh("");
                    }
                    tree.property_for(generic, sym)
                }
            };
            self.made.insert(sym, (made, generic));
            instances.give(generic, Item::Function(made), vec![ty]);
            if let Some(set) = self.set.get_mut(&sym) {
                let generic = generic_method(tree, "_put");
                let made = *set.get_or_insert_with(|| tree.setter_for(generic, sym));
                instances.give(generic, Item::Function(made), vec![ty]);
            }
        }
    }
}

/// The number of one of the methods in the library that the attributes are made of.
fn generic_method(tree: &Tree, name: &str) -> u32 {
    let is_it = |item: &Item| match *item {
        Item::Function(function) => {
            function < tree.prelude.functions && tree.name(tree.functions[function as usize].name) == name
        }
        Item::Class(_) => false,
    };
    tree.generics.iter().position(|generic| is_it(&generic.item)).expect("the library has them all") as u32
}

impl Checker<'_, '_> {
    /// Whether an attribute that isn't there will be, because a parser has it.
    pub(crate) fn is_argument(&mut self, name: Sym, ty: Ty) -> bool {
        if !self.is_parsed(ty) {
            return false;
        }
        let arguments = &mut self.lessons.arguments;
        let is_it = !arguments.is_settled || arguments.known.contains_key(self.tree.symbols.name(name));
        if is_it {
            arguments.wanted.push(name);
        }
        self.lessons.is_new |= is_it;
        is_it
    }

    /// Whether this is what a parser gives.
    pub(crate) fn is_parsed(&self, ty: Ty) -> bool {
        let Ty::Class(class) = ty else { return false };
        let class = self.out.known.classes[class as usize].name;
        self.tree.name(class) == "Namespace" && self.is_in_library(class, "argparse")
    }

    /// Whether code sets an attribute of what a parser gives. The next look has a method for that.
    pub(crate) fn sets_argument(&mut self, place: ExprId) -> bool {
        let Expr::Attribute { object, name } = self.tree[place] else { return false };
        if !self.is_parsed(self.out.types[object.index()]) || self.source.is_built_in(self.tree.span(place)) {
            return false;
        }
        let arguments = &mut self.lessons.arguments;
        arguments.wanted.push(name);
        self.lessons.is_new |= arguments.set.insert(name, arguments.set.get(&name).copied().flatten()).is_none();
        true
    }

    /// `getattr(args, name)` and the like. With a name that is written there it reads the same
    /// property as `args.name`.
    pub(crate) fn argument_by_name(&mut self, id: ExprId, what: What, name: &Named, values: &[ExprId]) -> Option<Ty> {
        let is_known = matches!(name, Named::Exactly(_));
        if let (What::Get | What::GetOr, true) = (what, is_known) {
            // The next look has a property for it, if a parser has it.
            let text = self.name_in_text(values[1]);
            let texts = &mut self.lessons.arguments.wanted_texts;
            if let Some(text) = text.filter(|text| !texts.contains(text)) {
                texts.push(text);
                self.lessons.is_new = true;
            }
            return None;
        }
        let file = self.source.module("argparse").expect("the class is from there");
        let function = match what {
            What::Set if is_known => "_with",
            What::Get => "_argument",
            What::GetOr => "_argument_or",
            What::Has => "_has_argument",
            What::Delete => "_drop_argument",
            What::Set => {
                let what = "setting an attribute of what a parser gives by a name that isn't written there is";
                self.report(Diagnostic::unsupported(what, self.tree.span(id)));
                return Some(Ty::Unknown);
            }
            _ => return None,
        };
        values.iter().for_each(|&value| _ = self.value(value));
        self.becomes_library_call_with(id, function, file, values)
    }

    /// The attribute can then also be what it is set to.
    pub(crate) fn learn_argument(&mut self, place: ExprId, found: Ty) {
        if found != Ty::Unknown
            && self.sets_argument(place)
            && let Expr::Attribute { name, .. } = self.tree[place]
        {
            let found = self.out.known.widened(found);
            let name = self.tree.symbols.name(name).to_string();
            self.lessons.arguments.found.entry(name).or_default().push(found);
        }
    }

    /// Compares what this look found with what the one before did.
    pub(crate) fn settle_arguments(&mut self) {
        let mut known = HashMap::new();
        for (name, types) in std::mem::take(&mut self.lessons.arguments.found) {
            // An empty list is one of whatever the others have in theirs.
            let is_told =
                |kind| types.iter().any(|&ty| !matches!(ty, Ty::Empty(_)) && self.out.known.kind(ty) == Some(kind));
            let mut types: Vec<Ty> =
                types.iter().copied().filter(|ty| !matches!(ty, &Ty::Empty(kind) if is_told(kind))).collect();
            for ty in types.iter_mut().filter(|ty| matches!(ty, Ty::Empty(_))) {
                *ty = self.out.known.settled(*ty);
            }
            let ty = self.union_of(&types);
            let sure = self.out.known.sure(ty);
            known.insert(name, if ty == Ty::None { (Ty::Bool, false) } else { (sure, sure == ty) });
        }
        let arguments = &mut self.lessons.arguments;
        let was_settled = std::mem::replace(&mut arguments.is_settled, known == arguments.known);
        self.lessons.is_new |= !(was_settled && arguments.is_settled);
        arguments.known = known;
    }

    /// The types for a method of a parser that makes an attribute: what the function in `type=`
    /// returns, if the method wants to know that, and what the attribute can be.
    pub(crate) fn types_of_argument(
        &mut self,
        id: ExprId,
        function: u32,
        args: &[Arg],
        of: Option<Ty>,
    ) -> Option<[Ty; 2]> {
        let name = self.tree.functions[function as usize].name;
        let text = self.tree.name(name);
        if !matches!(text, "add_argument" | "add_subparsers" | "set_defaults" | "_with")
            || !self.is_in_library(name, "argparse")
        {
            return None;
        }
        let has_function = args.iter().any(|arg| arg.name.is_some_and(|name| self.tree.name(name) == "type"));
        let of = of.unwrap_or(if has_function { Ty::Unknown } else { Ty::Str });
        let mut kept = vec![];
        for (name, types) in self.held_by(id, text, args, of)? {
            self.lessons.arguments.found.entry(name.clone()).or_default().extend(types);
            kept.push(self.lessons.arguments.known.get(&name).map(|held| held.0));
        }
        let first = kept.first().copied().flatten();
        if kept.iter().any(|&other| other != first) && first.is_some() {
            let problem =
                Diagnostic::unsupported("several defaults of different types in one call are", self.tree.span(id));
            self.report(problem.help("write a call for each of them"));
        }
        // What makes no attribute can have any type, but a command has a name anyway.
        let any = if text == "add_subparsers" { Ty::Str } else { Ty::Bool };
        let ty = if kept.is_empty() { Some(any) } else { first.filter(|_| self.lessons.arguments.is_settled) };
        Some([of, ty.unwrap_or(Ty::Unknown)])
    }

    /// The attributes that a call makes, and everything that they can be.
    fn held_by(&mut self, id: ExprId, method: &str, args: &[Arg], of: Ty) -> Option<Vec<(String, Vec<Ty>)>> {
        let tree = self.tree;
        let given = |name: &str| args.iter().find(|a| a.name.is_some_and(|n| tree.name(n) == name)).map(|a| a.value);
        let types = &self.out.types;
        let ty = |name: &str| given(name).map(|value| types[value.index()]);
        let text = |value: ExprId| match tree[value] {
            Expr::Str(text) => Some(&*tree.texts[text as usize]),
            _ => None,
        };
        let is_true = |name: &str| given(name).is_some_and(|value| matches!(tree[value], Expr::Bool(true)));
        let is_hidden = |value: ExprId| matches!(tree[value], Expr::Name(s) if tree.symbols.name(s) == "SUPPRESS");
        if method == "set_defaults" {
            let names = args.iter().filter_map(|arg| Some((tree.name(arg.name?).to_string(), arg.value)));
            let all = names.map(|(name, value)| (name, vec![types[value.index()]])).collect::<Vec<_>>();
            return Some(all.into_iter().map(|(name, types)| (name, self.widened_types(types))).collect());
        }
        if method == "_with" {
            let [_, name, value] = args else { return None };
            let types = vec![types[value.value.index()]];
            return Some(vec![(text(name.value)?.to_string(), self.widened_types(types))]);
        }
        let names: Option<Vec<&str>> =
            args.iter().filter(|arg| arg.name.is_none()).map(|arg| text(arg.value)).collect();
        let named = given("dest").map(text);
        let (Some(names), None | Some(Some(_))) = (names, named) else {
            let what = "an argument whose name isn't written out is";
            let problem = Diagnostic::unsupported(what, tree.span(id));
            self.report(problem.help("the names decide which attributes there are"));
            return None;
        };
        let dest = named.flatten().map(str::to_string).or_else(|| name_for(&names));
        let Some(dest) = dest else { return Some(vec![]) };
        if method == "add_subparsers" {
            return Some(vec![(dest, if is_true("required") { vec![Ty::Str] } else { vec![Ty::Str, Ty::None] })]);
        }
        let is_option = names.len() > 1 || names.first().is_some_and(|name| name.starts_with('-'));
        let nargs = given("nargs").filter(|&value| !matches!(tree[value], Expr::NoneValue));
        let is_maybe = nargs.and_then(text) == Some("?");
        let has_many = nargs.is_some() && !is_maybe;
        let action = given("action").map_or(Some("store"), text).unwrap_or("both");
        let constant = ty("const").unwrap_or(Ty::None);
        let default = given("default").filter(|&value| !is_hidden(value));
        let list = |checker: &mut Self, ty: Ty| checker.out.known.sequence_of(ty, Kind::List);
        let one = if has_many { list(self, of) } else { of };
        let mut types = vec![match action {
            "store" | "extend" => one,
            "store_true" | "store_false" | "both" => Ty::Bool,
            "store_const" => constant,
            "append" => list(self, one),
            "append_const" => list(self, constant),
            "count" => Ty::Int,
            _ => return Some(vec![]),
        }];
        // A text goes through the function for the type.
        let is_read = |ty: Ty| ty == Ty::Str && matches!(action, "store" | "append") && !has_many;
        if is_maybe && is_option {
            types.extend(Some(constant).filter(|&ty| !is_read(ty)));
        }
        match default.map(|value| self.out.types[value.index()]) {
            Some(ty) => types.extend(Some(ty).filter(|&ty| !is_read(ty))),
            None if given("default").is_some() || matches!(action, "store_true" | "store_false") => {}
            None if is_true("required") || !is_option && !is_maybe => {}
            None => types.push(Ty::None),
        }
        Some(vec![(dest, self.widened_types(types))])
    }

    fn widened_types(&mut self, types: Vec<Ty>) -> Vec<Ty> {
        types.into_iter().map(|ty| self.out.known.widened(ty)).collect()
    }
}

/// `--dry-run` becomes `dry_run`, and the first long name decides.
fn name_for(names: &[&str]) -> Option<String> {
    let is_long = |name: &&&str| name.len() > 2 && name.starts_with("--");
    let is_wide = |name: &&&str| name.chars().count() > 2;
    let name = names.iter().find(is_long).or_else(|| names.iter().find(is_wide)).or(names.first())?;
    let name = if name.starts_with('-') { name.trim_start_matches('-').replace('-', "_") } else { name.to_string() };
    Some(name).filter(|name| !name.is_empty())
}
