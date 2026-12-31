//! The types in a pickle, as the runtime reads them.

use crate::Program;
use crate::forms::name_of_class;
use std::collections::HashMap;
use std::fmt::Write;
use typhon_abi::Type;
use typhon_base::Source;
use typhon_check::{Kind, Ty};
use typhon_syntax::Like;

/// The lines up to now, and the number of each type and each class.
#[derive(Default)]
struct Table {
    lines: Vec<String>,
    types: HashMap<Ty, usize>,
    classes: HashMap<u16, usize>,
}

impl Program<'_, '_> {
    /// One line for each type that can be in a value, the first of which is for the value
    /// itself. Types inside of others stand there by the number of their line. A letter says
    /// what each is, and after it come its shape and what is inside:
    ///
    /// `i`, `f`, `b`, `s` and `n` for `None`; `B` and `A` for `bytes` and `bytearray`; `L`, `R`,
    /// `S` and `F` for a list, a tuple of any length, a set and a `frozenset`, which has the shape
    /// of its class, too; `D` for a dictionary; `T` for a tuple; `U` for one of several types; `C`
    /// for an object of one of several classes, which are `O` or `N` for a named tuple, with their
    /// module, their name, and each attribute as `name:type`.
    pub(crate) fn types_in_pickle(&self, ty: Ty) -> String {
        let mut table = Table::default();
        self.pickled_type(ty, &mut table);
        table.lines.join("\n")
    }

    fn pickled_type(&self, ty: Ty, table: &mut Table) -> usize {
        if let Some(&known) = table.types.get(&ty) {
            return known;
        }
        let here = table.lines.len();
        table.types.insert(ty, here);
        table.lines.push(String::new());
        let known = &self.checked.known;
        let shape = |ty: Ty| match self.machine(Some(ty)) {
            Type::Ref(shape) | Type::Value(shape) => shape.0,
            _ => 0,
        };
        let mut line = match ty {
            Ty::Int => "i".into(),
            Ty::Float => "f".into(),
            Ty::Bool => "b".into(),
            Ty::Str => "s".into(),
            Ty::None => "n".into(),
            Ty::List(_) => {
                let kinds = if known.has_bytes(ty) { ['B', 'A'] } else { ['R', 'L'] };
                format!("{} {}", kinds[(known.kind(ty) == Some(Kind::List)) as usize], shape(ty))
            }
            Ty::Tuple(_) => format!("T {}", self.machine(Some(ty)).code()),
            Ty::Dict(_) => format!("D {}", shape(ty)),
            Ty::Set(_) => format!("S {}", shape(ty)),
            Ty::Maybe(_) | Ty::Union(_) => "U".into(),
            Ty::Class(class) if self.is_frozen_set(class) => {
                format!("F {} {}", shape(ty), self.shape_of_class(class).0)
            }
            Ty::Class(_) => format!("C {}", self.machine(Some(ty)).code()),
            _ => "?".into(),
        };
        let inside: Vec<Ty> = match ty {
            Ty::List(_) if known.has_bytes(ty) => vec![],
            Ty::List(_) | Ty::Set(_) => known.item(ty).into_iter().collect(),
            Ty::Tuple(_) => known.parts(ty).unwrap_or_default().to_vec(),
            Ty::Dict(_) => known.entry(ty).map(<[Ty; 2]>::from).into_iter().flatten().collect(),
            Ty::Maybe(_) | Ty::Union(_) => {
                let mut all = known.choices(known.sure(ty));
                all.extend(matches!(ty, Ty::Maybe(_)).then_some(Ty::None));
                all
            }
            Ty::Class(class) if self.is_frozen_set(class) => {
                known.classes[class as usize].fields[0].ty.into_iter().collect()
            }
            _ => vec![],
        };
        for ty in inside {
            _ = write!(line, " {}", self.pickled_type(ty, table));
        }
        if line.starts_with('C') {
            let mut family: Vec<u16> = vec![];
            for class in known.alternatives(ty).into_iter().filter_map(|ty| known.class_number(ty)) {
                family.extend(known.family(class).filter(|class| self.is_made(*class)));
            }
            for class in family {
                _ = write!(line, " {}", self.pickled_class(class, table));
            }
        }
        table.lines[here] = line;
        here
    }

    fn pickled_class(&self, class: u16, table: &mut Table) -> usize {
        if let Some(&known) = table.classes.get(&class) {
            return known;
        }
        let here = table.lines.len();
        table.classes.insert(class, here);
        table.lines.push(String::new());
        let code = &self.tree.classes[class as usize];
        let name = name_of_class(self.tree, code);
        let own = self.tree.name_of_class(code.name);
        let module = name.strip_suffix(&*own).and_then(|rest| rest.strip_suffix('.')).unwrap_or("builtins");
        let kind = if code.like == Like::Tuple { "N" } else { "O" };
        let mut line = format!("{kind} {} {module} {own}", self.shape_of_class(class).0);
        for field in &self.checked.known.classes[class as usize].fields {
            let ty = self.pickled_type(field.ty.unwrap_or(Ty::None), table);
            _ = write!(line, " {}:{ty}", self.tree.full_name(field.name));
        }
        table.lines[here] = line;
        here
    }

    fn is_frozen_set(&self, class: u16) -> bool {
        let code = &self.tree.classes[class as usize];
        Source::is_library(code.file as usize) && self.tree.name(code.name) == "frozenset"
    }
}
