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
        _ => return None,
    })
}

/// The same for a class of `collections`.
fn class_like(name: &str) -> Option<&'static str> {
    Some(match name {
        "OrderedDict" => "_OrderedDict",
        "defaultdict" => "_defaultdict",
        "Counter" => "_Counter",
        "deque" => "_deque",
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
            let class = [Builtin::List, Builtin::Set, Builtin::Dict, Builtin::Str, Builtin::Int, Builtin::Float]
                .into_iter()
                .find(|&builtin| builtin.name() == word)
                .and_then(class_for)
                .or_else(|| class_like(word.rsplit('.').next().unwrap_or(word)));
            found.extend(class.filter(|class| !found.contains(class)));
        }
    }
    found
}

impl Parser<'_> {
    /// Puts a class of the library in the place of a built-in type that is a base of the class that
    /// comes next. `first` is the base that is written first.
    pub(super) fn built_in_bases(&mut self, first: &mut Option<Name>) -> Result<()> {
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
        let of_collections = |name: Name| {
            let class = self.tree.classes.iter().find(|class| class.name.sym == name.sym)?;
            (Some(class.file as usize) == collections).then(|| class_like(self.tree.name(class.name)))?
        };
        let written = self.tree.bases[start..].iter().filter_map(|base| match base.1 {
            Base::Class(name, _) => {
                Some((name, name.sym.builtin().and_then(class_for).or_else(|| of_collections(name))?))
            }
            _ => None,
        });
        let written: Vec<(Name, &str)> = written.collect();
        if let [_, second, ..] = written[..] {
            let title = "a class can only have one built-in type as its base";
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(second.0), "");
            return Err(Box::new(problem.also(self.tree.name_span(written[0].0), "the first one")));
        }
        let Some(&(name, class)) = written.first() else { return Ok(()) };
        let file = match name.sym.builtin() {
            Some(_) => Source::BASED,
            None => collections.unwrap_or(Source::BASED),
        };
        self.library_file(file)?;
        let sym = self.of_library(file, class);
        let is_it = |other: &Name| other.at == name.at;
        for (_, base) in &mut self.tree.bases[start..] {
            if let Base::Class(other, _) = base
                && is_it(other)
            {
                other.sym = sym;
            }
        }
        let more = self.tree.more_bases.iter_mut().filter(|base| base.0 == own).map(|base| &mut base.1);
        first.iter_mut().chain(more).filter(|other| is_it(other)).for_each(|other| other.sym = sym);
        Ok(())
    }
}
