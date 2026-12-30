//! Classes with a built-in type as their base, such as `class Stack(list[int])`. Their base is a
//! class of the library, which has a list as its only attribute. That one stands for the object
//! wherever the class has nothing of its own.

use super::*;

/// The class of the library that stands for a built-in type as a base.
fn class_for(builtin: Builtin) -> Option<&'static str> {
    Some(match builtin {
        Builtin::List => "_list",
        Builtin::Set => "_set",
        Builtin::Dict => "_dict",
        Builtin::Str => "_str",
        Builtin::Int => "_int",
        Builtin::Float => "_float",
        Builtin::Tuple => "_tuple",
        Builtin::Bytes => "_bytes",
        Builtin::ByteArray => "_bytearray",
        _ => return None,
    })
}

/// The same for a class of the library.
fn class_like(name: &str) -> Option<&'static str> {
    Some(match name {
        "OrderedDict" => "_OrderedDict",
        "defaultdict" => "_defaultdict",
        "Counter" => "_Counter",
        "deque" => "_deque",
        "frozenset" | "FrozenSet" => "_frozenset",
        "complex" => "_complex",
        _ => return None,
    })
}

/// The names in the library of what stands for the built-in bases in a text. Those of enums can
/// be among them.
pub(super) fn names_for(text: &str) -> Vec<&'static str> {
    let mut found = vec![];
    let headers = text.match_indices("class ").filter_map(|(at, _)| text[at..].split_once('('));
    for (_, bases) in headers {
        let bases = bases.split_once(':').map_or(bases, |header| header.0);
        let words = bases.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '.');
        for word in words {
            let builtin = Builtin::ALL.iter().copied().find(|builtin| builtin.name() == word);
            let class = builtin.and_then(class_for).or_else(|| class_like(word.rsplit('.').next().unwrap_or(word)));
            let row = (class == Some("_tuple")).then_some("_row");
            for class in class.into_iter().chain(row) {
                if !found.contains(&class) {
                    found.push(class);
                }
            }
        }
    }
    found
}

impl Parser<'_> {
    /// Puts a class of the library in the place of a built-in type that is a base of the class that
    /// comes next. `first` is the base that is written first, with its type parameters.
    pub(super) fn built_in_bases(&mut self, first: &mut Option<Name>, types: &mut Option<ExprId>) -> Result<()> {
        let own = self.tree.classes.len() as u32;
        let start = self.tree.bases.partition_point(|base| base.0 < own);
        let collections = self.source.files().iter().position(|file| file.module == "collections");
        let is_below = |base: &(u32, Base)| {
            let Base::Class(name, _) = base.1 else { return false };
            let class = self.tree.classes.iter().find(|class| class.name.sym == name.sym);
            class.is_some_and(|class| Some(class.file as usize) == collections)
        };
        if self.tree.bases[start..].iter().any(is_below) {
            // The compiler writes what `copy` does for each of them, and that has its place there.
            self.library_file(Source::VALUES)?;
        }
        let of_library = |name: Name| {
            // `frozenset` and `complex` need no import.
            let is_everywhere = |file: u32| [Source::FUNCTIONS, Source::VALUES].contains(&(file as usize));
            let looks_same =
                |class: &&Class| is_everywhere(class.file) && self.tree.symbols.look_same(class.name.sym, name.sym);
            let mut classes = self.tree.classes.iter();
            let class =
                classes.clone().find(|class| class.name.sym == name.sym).or_else(|| classes.find(looks_same))?;
            let is_there = is_everywhere(class.file) || Some(class.file as usize) == collections;
            is_there.then(|| class_like(self.tree.name(class.name)))?
        };
        let written = self.tree.bases[start..].iter().filter_map(|base| match base.1 {
            Base::Class(name, _) => Some((name, name.sym.builtin().and_then(class_for).or_else(|| of_library(name))?)),
            _ => None,
        });
        let written: Vec<(Name, &str)> = written.collect();
        if let [_, second, ..] = written[..] {
            let title = "a class can only have one built-in type as its base";
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(second.0), "");
            return Err(Box::new(problem.also(self.tree.name_span(written[0].0), "the first one")));
        }
        let Some(&(name, mut class)) = written.first() else { return Ok(()) };
        let file = match class {
            "_OrderedDict" | "_defaultdict" | "_Counter" | "_deque" => collections.unwrap_or(Source::BASED),
            _ => Source::BASED,
        };
        self.library_file(file)?;
        let is_it = |other: &Name| other.at == name.at;
        let given = self.tree.bases[start..].iter().find_map(|base| match base.1 {
            Base::Class(other, given) if is_it(&other) => given,
            _ => None,
        });
        let mut own_types = given;
        if let (Some(Builtin::Tuple), Some(given)) = (name.sym.builtin(), given) {
            if matches!(self.tree[given], Expr::Tuple(items) if items.len == 0) {
                return unsupported("`tuple[()]` as a base is", self.tree.name_span(name));
            }
            if let Expr::Spread(item) = self.tree[given] {
                (class, own_types) = ("_row", Some(item));
            } else {
                // The library has a class for any tuple, whose type parameter is all of it.
                let object = self.add(Expr::Name(name.sym), name.at);
                own_types = Some(self.add(Expr::Item { object, index: given }, name.at));
            }
        }
        let sym = self.of_library(file, class);
        for (_, base) in &mut self.tree.bases[start..] {
            if let Base::Class(other, given) = base
                && is_it(other)
            {
                (other.sym, *given) = (sym, own_types);
            }
        }
        if let Some(first) = first.as_mut().filter(|first| is_it(first)) {
            (first.sym, *types) = (sym, own_types);
        }
        for (_, other, given) in self.tree.more_bases.iter_mut().filter(|base| base.0 == own) {
            if is_it(other) {
                (other.sym, *given) = (sym, own_types);
            }
        }
        Ok(())
    }
}
