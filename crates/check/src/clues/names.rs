//! What a name alone says. Nothing proves it, so it comes last, and is always marked as a guess.

use super::functions::slot_for;
use super::{Clues, Slot, is_open, name_at};
use crate::Ty;
use typhon_base::Source;
use typhon_syntax::{ClassKind, MethodKind, Tree};

/// What most programs keep in a variable with some name.
enum Usual {
    Is(Ty),
    ListOf(Ty),
    /// An object of the class that it is in, or of the one that this belongs to.
    Own,
}

/// Looks at the last word, which says what something is: `file_name`, `max_count`.
fn usual(name: &str) -> Option<Usual> {
    let words = name.trim_matches('_');
    if let Some(("is" | "has" | "can" | "should", _)) = words.split_once('_') {
        return Some(Usual::Is(Ty::Bool));
    }
    Some(match words.rsplit('_').next()? {
        "name" | "text" | "title" | "label" | "message" | "msg" | "word" | "line" | "path" | "filename" | "url"
        | "email" | "prefix" | "suffix" | "description" | "char" | "letter" | "s" => Usual::Is(Ty::Str),
        "n" | "i" | "j" | "count" | "size" | "index" | "idx" | "number" | "num" | "code" | "limit" | "width"
        | "height" | "depth" | "length" | "year" | "month" | "day" | "age" | "port" | "seed" => Usual::Is(Ty::Int),
        "verbose" | "debug" | "reverse" | "force" | "quiet" | "enabled" | "strict" => Usual::Is(Ty::Bool),
        "names" | "words" | "lines" | "texts" => Usual::ListOf(Ty::Str),
        "numbers" | "nums" => Usual::ListOf(Ty::Int),
        "next" | "prev" | "previous" | "parent" | "left" | "right" | "child" | "other" => Usual::Own,
        _ => return None,
    })
}

impl Clues {
    /// Goes by the names of parameters and attributes that nothing else says anything about.
    /// Returns whether there was one.
    pub(super) fn guess_by_name(&mut self, source: &Source, tree: &Tree) -> bool {
        let mut open: Vec<(Slot, Option<u16>)> = vec![];
        for function in &tree.functions {
            let own = function.class.filter(|_| function.kind != MethodKind::Static).map(|class| class as u16);
            let params = tree.params(function).iter().filter(|param| param.ty.is_none());
            open.extend(params.map(|param| (slot_for(source, tree, param.name), own)));
        }
        for (number, class) in self.types.classes.iter().enumerate() {
            if class.kind == ClassKind::Written {
                open.extend(class.fields.iter().map(|field| (field.name.at, Some(number as u16))));
            }
        }
        let mut is_new = vec![];
        for (slot, own) in open {
            let (root, known) = (self.root(slot), self.known(slot).unwrap_or(Ty::Unknown));
            // What is the same as something that has a guess already gets that one.
            let has_one = is_new.contains(&root) || self.guesses.contains_key(&slot) || self.is_opened(slot);
            if slot >= super::MADE_UP || !is_open(known) || has_one {
                continue;
            }
            let name = name_at(source, slot);
            let Some(ty) = usual(source.snippet(name)).and_then(|usual| self.usual_type(usual, own)) else { continue };
            let ty = if known == Ty::None { self.types.maybe(ty) } else { ty };
            self.guesses.insert(slot, (ty, name));
            is_new.push(root);
        }
        !is_new.is_empty()
    }

    fn usual_type(&mut self, usual: Usual, own: Option<u16>) -> Option<Ty> {
        let classes = &self.types.classes;
        let above = |&class: &u16| classes[class as usize].base.filter(|&base| is_written(classes, base));
        Some(match usual {
            Usual::Is(ty) => ty,
            Usual::ListOf(ty) => self.types.list_of(ty),
            // The parts of an expression are expressions, and not only sums.
            Usual::Own => Ty::Class(std::iter::successors(own.filter(|&own| is_written(classes, own)), above).last()?),
        })
    }
}

fn is_written(classes: &[crate::types::Class], class: u16) -> bool {
    classes[class as usize].kind == ClassKind::Written
}
