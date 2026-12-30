//! Objects that get attributes which their class doesn't mention, because the program only knows
//! their names while it runs. The classes of those have a hidden attribute with a dictionary for
//! what is in no other place. The same dictionary says in which order an object got all of its
//! attributes, for programs that ask for that where nobody else can tell.

use crate::asked::Reply;
use crate::by_name::{How, Named, OBJECT, Parts, What};
use crate::types::{Field, Member};
use crate::walk::Checker;
use crate::written::Asked;
use crate::{Ty, Types, Use};
use std::collections::{HashMap, HashSet};
use typhon_base::Source;
use typhon_syntax::{Do, Expr, ExprId, Name, Say, Stmt, StmtKind, Sym, Tree};

/// The hidden attribute of a class, and the `None` that it starts with.
struct Hidden {
    name: Name,
    starts: ExprId,
}

/// The classes whose objects can get more, as far as the looks at a program found them.
#[derive(Default)]
pub(crate) struct Extras {
    hidden: HashMap<u16, Hidden>,
    found: Vec<(u16, u32)>,
    /// Those that some name from the run time gives an attribute.
    any_name: HashSet<u16>,
    /// Those whose dictionary also has the names of all other attributes, in order.
    ordered: HashSet<u16>,
    /// The values of classes that an object can replace with one of its own.
    pub replaced: HashSet<(usize, Sym)>,
}

impl Extras {
    /// Adds what the hidden attributes need to the tree.
    pub fn apply(&mut self, tree: &mut Tree) {
        for (class, at) in self.found.drain(..) {
            let sym = tree.symbols.fresh("__dict__");
            let span = tree.name_span(tree.classes[class as usize].name);
            let starts = tree.add_made(Expr::NoneValue, span);
            self.hidden.insert(class, Hidden { name: Name { sym, at }, starts });
        }
    }

    pub fn is_empty(&self) -> bool {
        self.hidden.is_empty()
    }
}

impl Types {
    /// The name of the hidden dictionary that the objects of a class have.
    pub(crate) fn extras(&self, class: u16) -> Option<Sym> {
        let known = &self.classes[class as usize];
        known.extras.map(|at| known.fields[at as usize].name.sym)
    }
}

impl Checker<'_, '_> {
    /// Notes that the objects of a class need the dictionary. Returns the first class above it for
    /// which that is so.
    pub(crate) fn note_extras(&mut self, class: u16) -> Option<u16> {
        let is_own = |class: &u16| {
            let name = self.out.known.classes[*class as usize].name;
            self.has_dictionary(*class) && !self.source.is_built_in(self.tree.name_span(name))
        };
        let above = |&class: &u16| self.out.known.classes[class as usize].base.filter(is_own);
        let first = std::iter::successors(Some(class).filter(is_own), above).last()?;
        let is_known = self.out.known.classes[class as usize].extras.is_some()
            || self.lessons.extras.hidden.contains_key(&first)
            || self.lessons.extras.found.iter().any(|found| found.0 == first);
        if !is_known {
            self.lessons.extras.found.push((first, self.tree.classes[first as usize].name.at));
            self.lessons.is_new = true;
        }
        Some(first)
    }

    fn note_any_name(&mut self, class: u16) {
        if let Some(first) = self.note_extras(class)
            && self.lessons.extras.any_name.insert(first)
        {
            self.lessons.is_new = true;
        }
    }

    /// Whether objects of a class can have attributes with any name.
    pub(crate) fn takes_any_name(&self, class: u16) -> bool {
        !self.lessons.extras.any_name.is_empty()
            && self.bases_of(class).any(|class| self.lessons.extras.any_name.contains(&class))
    }

    /// Notes that somebody asks in which order the objects of a class got their attributes.
    pub(crate) fn note_ordered(&mut self, class: u16) {
        if let Some(first) = self.note_extras(class)
            && self.lessons.extras.ordered.insert(first)
        {
            self.lessons.is_new = true;
        }
    }

    pub(crate) fn is_ordered(&self, class: u16) -> bool {
        !self.lessons.extras.ordered.is_empty()
            && self.bases_of(class).any(|class| self.lessons.extras.ordered.contains(&class))
    }

    /// Notes that an object has the attribute from here on, or that it lacks it.
    pub(crate) fn note_set(&mut self, place: ExprId, is_gone: bool) {
        let Expr::Attribute { object, name } = self.tree[place] else { return };
        let ty = self.out.types[object.index()];
        if self.lessons.extras.ordered.is_empty() || !matches!(ty, Ty::Class(_) | Ty::Union(_)) {
            return;
        }
        let is_noted = |&class: &u16| {
            let known = &self.out.known.classes[class as usize];
            let is_own = |at: usize| !Source::is_library(self.source.file_of(known.fields[at].name.at));
            let is_seen =
                |member| matches!(member, Member::Field(at) if !known.is_hidden(at as usize) && is_own(at as usize));
            self.is_ordered(class) && known.member(name).is_some_and(is_seen)
        };
        let Some(class) = self.classes_by_name(ty).into_iter().find(is_noted) else { return };
        let known = &self.out.known.classes[class as usize];
        let field = known.fields.iter().find(|field| field.name.sym == name).expect("it was just found");
        let name = Named::Exactly(self.tree.full_name(field.name).into_owned());
        let what = if is_gone { What::Forget } else { What::Note };
        let asked = Asked { what, how: How::Raw, name, takes: vec![ty] };
        if let Some((function, _)) = self.function_for(asked, self.tree.span(place)) {
            self.out.notes.insert(place, function);
            self.note_call(place, function);
        }
    }

    /// The function behind that.
    pub(crate) fn note_in_order(&self, asked: &Asked) -> Vec<Do> {
        let Named::Exactly(text) = &asked.name else { unreachable!("the statement has the name") };
        let classes = self.classes_by_name(asked.takes[0]).into_iter().filter(|&class| self.is_ordered(class));
        let note = |class: u16| {
            let hidden = self.out.known.extras(class)?;
            let args = vec![OBJECT.attribute(hidden), Say::Text(text.clone())];
            let then = match asked.what {
                What::Note => Do::Put(OBJECT, hidden, Say::Call(self.library_name("_with_place"), args)),
                _ => Do::Say(Say::Call(self.library_name("_drop_name"), args)),
            };
            Some(Do::If(self.test_for(asked.takes[0], class), vec![then, Do::Return(Say::None)]))
        };
        classes.filter_map(note).collect()
    }

    /// Notes which objects get an attribute that their class doesn't mention, if this sets one.
    pub(crate) fn note_extras_of(&mut self, asked: &Asked) {
        if asked.what != What::Set || self.is_one_of_classes(asked.takes[0]) {
            return;
        }
        for class in self.classes_by_name(asked.takes[0]) {
            let known = &self.out.known.classes[class as usize];
            let is_frozen = known.data.is_some_and(|data| data.frozen);
            if asked.how == How::Hooked && (is_frozen || known.method(Sym::SET_ATTR).is_some()) {
                continue;
            }
            let is_exact = matches!(asked.name, Named::Exactly(_));
            if is_exact
                && let Some(known) = self.known_names(class, &asked.name).first()
                && let Some(found) = self.descriptor(class, known.name)
            {
                if asked.how == How::Own || !found.comes_first() {
                    self.note_extras(class);
                }
                continue;
            }
            self.note_replaced(class, &asked.name);
            if !is_exact || self.names_for(asked.how, class, &asked.name).is_empty() {
                self.note_any_name(class);
            }
        }
    }

    /// Notes which values of a class an object can replace, if it has a place for one like that.
    fn note_replaced(&mut self, class: u16, name: &Named) {
        let tree = self.tree;
        for class in self.bases_of(class).map(usize::from).collect::<Vec<_>>() {
            for shared in tree.shared[tree.classes[class].shared.range()].iter().filter(|shared| !shared.is_default) {
                let key = (class, shared.name.sym);
                let has_value = shared.value != ExprId::PLACEHOLDER && self.constant(shared.value) != Ty::Unknown;
                if has_value && name.can_be(&tree.full_name(shared.name)) && self.lessons.extras.replaced.insert(key) {
                    self.lessons.is_new = true;
                }
            }
        }
    }

    /// Adds the hidden dictionary of a class after its other attributes.
    pub(crate) fn add_extras(&mut self, class: usize) {
        let Some(hidden) = self.lessons.extras.hidden.get(&(class as u16)) else { return };
        let (name, starts) = (hidden.name, hidden.starts);
        if self.out.known.classes[class].extras.is_some() {
            return;
        }
        let any = self.whatever(Sym::ANY);
        let dict = self.out.known.dict_of(Ty::Str, any);
        let ty = self.out.known.maybe(dict);
        self.out.types[starts.index()] = Ty::None;
        let known = &mut self.out.known.classes[class];
        known.extras = Some(known.fields.len() as u32);
        known.fields.push(Field { name, ty: Some(ty), declared: None, default: Some(starts), lack: None });
        known.beside += u16::from(known.data.is_some());
    }

    /// `Class.name`, where `name` is an attribute that starts with a plain value. The class still
    /// has that one, unless some statement gives it another.
    pub(crate) fn reads_default(&mut self, id: ExprId, class: u16, (at, name): (u32, Sym)) -> bool {
        let tree = self.tree;
        let Some(default) = self.out.known.classes[class as usize].fields[at as usize].default else { return false };
        let is_plain =
            matches!(tree[default], Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Bool(_) | Expr::NoneValue);
        let is_class = |object: ExprId| matches!(tree[object], Expr::Name(sym) if matches!(self.out.scope.get(sym), Use::Class(_)));
        let sets = |stmt: &Stmt| {
            let place = match stmt.kind {
                StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => place,
                StmtKind::Change { place, .. } | StmtKind::Delete(place) => place,
                _ => return false,
            };
            matches!(tree[place], Expr::Attribute { object, name: other } if other == name && is_class(object))
        };
        if !is_plain || tree.stmts.iter().any(sets) {
            return false;
        }
        self.lessons.replies.push(Reply::Same(id, default));
        self.lessons.is_new = true;
        true
    }

    /// Whether objects with this type can have an attribute that no class of them mentions.
    pub(crate) fn can_be_extra(&self, class: u16, name: Sym) -> bool {
        self.takes_any_name(class) && self.out.known.classes[class as usize].member(name).is_none()
    }

    /// Looks for the name in the hidden dictionaries of the objects, once no other place has it.
    pub(crate) fn code_for_extras(&self, asked: &Asked, parts: &Parts) -> Vec<Do> {
        if self.is_one_of_classes(asked.takes[0]) {
            return vec![];
        }
        let classes = self.classes_by_name(asked.takes[0]);
        let known = &self.out.known;
        let is_first = |&class: &u16| {
            let mut above = self.bases_of(class).skip(1);
            !above.any(|above| classes.contains(&above) && known.extras(above).is_some())
        };
        let mut all = vec![];
        let can_have = |class: &u16| self.takes_any_name(*class) || parts.how == How::Own;
        for class in classes.iter().copied().filter(is_first).filter(can_have) {
            if let Some(hidden) = known.extras(class) {
                let then = self.in_dictionary(parts, hidden);
                all.push(Do::If(self.test_for(asked.takes[0], class), then));
            }
        }
        all
    }

    /// What happens to a name in the hidden dictionary of an object.
    pub(crate) fn in_dictionary(&self, parts: &Parts, hidden: Sym) -> Vec<Do> {
        let all = || OBJECT.attribute(hidden);
        let call = |function: &str, more: Vec<Say>| {
            let args = [all(), parts.name.clone()].into_iter().chain(more).collect();
            Say::Call(self.library_name(function), args)
        };
        let is_there = call("_has_name", vec![]);
        match parts.what {
            What::Get | What::GetOr => vec![Do::If(is_there, vec![Do::Return(call("_name_of", vec![]))])],
            What::Has => vec![Do::If(is_there, vec![Do::Return(Say::Bool(true))])],
            What::Delete => {
                vec![Do::If(is_there, vec![Do::Say(call("_drop_name", vec![])), Do::Return(Say::None)])]
            }
            What::Set => {
                let with = call("_with_name", vec![parts.last.clone()]);
                vec![Do::Put(OBJECT, hidden, with), Do::Return(Say::None)]
            }
            _ => vec![],
        }
    }
}
