//! `object.__dict__[name]` and `object.__dict__.get(name)`, which find what the object itself has.
//! Neither its class nor a method like `__getattr__` has a say in that, and nobody needs a
//! dictionary with all the attributes for it.

use crate::Ty;
use crate::by_name::{How, Named, OBJECT, Parts, What};
use crate::types::Member;
use crate::walk::Checker;
use crate::written::Asked;
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Builtin, Do, Expr, ExprId, Say, Sym};

impl Checker<'_, '_> {
    /// The object before `.__dict__`, where the code only wants one of its attributes.
    pub(crate) fn owner_of(&self, dictionary: ExprId) -> Option<ExprId> {
        let owner = self.given_to(dictionary, "_own_dict")?;
        // A `SimpleNamespace` really has such a dictionary, and so does what a parser gives.
        let ty = self.out.types[owner.index()];
        let is_space = matches!(ty, Ty::Class(class) if self.is_namespace_below(class)) || self.is_parsed(ty);
        (!is_space).then_some(owner)
    }

    /// The first argument, if this is a call of one of the functions behind `vars`.
    fn given_to(&self, call: ExprId, function: &str) -> Option<ExprId> {
        let Expr::Call { callee, args } = self.tree[call] else { return None };
        let is_it = |function: &typhon_syntax::Function| {
            function.name.sym == callee && self.source.file_of(function.name.at) == Source::VALUES
        };
        (self.tree.symbols.name(callee) == function && self.tree.functions.iter().any(is_it))
            .then(|| self.tree.args[args.start as usize].value)
    }

    /// `vars(args).pop(name)` for what a parser gives.
    fn take_argument(&mut self, id: ExprId, args: &[Arg]) -> Option<Ty> {
        let space = self.given_to(args[0].value, "_vars").or_else(|| self.given_to(args[0].value, "_own_dict"))?;
        let ty = self.out.types[space.index()];
        let function = match args.len() {
            2 => "_take_argument",
            3 => "_take_argument_or",
            _ => return None,
        };
        if !self.is_parsed(ty) {
            return None;
        }
        let file = self.source.module("argparse").expect("the class is from there");
        let all: Vec<ExprId> = [space].into_iter().chain(args[1..].iter().map(|arg| arg.value)).collect();
        self.becomes_library_call_with(id, function, file, &all)
    }

    /// Whether this is where a `@cached_property` keeps its value, or what says if it is there.
    pub(crate) fn is_behind(&self, name: Sym) -> bool {
        self.tree.kept.iter().any(|kept| kept.1 == name || kept.2 == name)
    }

    /// Whether `object.name` was written as `object.__dict__["name"]`, and is something else.
    pub(crate) fn is_only_own(&self, id: ExprId, is_read: bool) -> bool {
        if !self.tree.own_attributes.contains(&id) {
            return false;
        }
        let Expr::Attribute { object, name } = self.tree[id] else { return false };
        if self.is_behind(name) {
            return false;
        }
        let Ty::Class(class) = self.out.types[object.index()] else { return true };
        let known = &self.out.known;
        let is_field = |class: u16| match known.classes[class as usize].member(name) {
            Some(Member::Field(at)) => {
                !is_read || !known.can_lack(class, at) && known.value_in(class, at, class).is_none()
            }
            _ => false,
        };
        !known.family(class).all(is_field)
    }

    /// What says whether an object only shows the value of its class. Only its dictionary has to
    /// know that.
    pub(crate) fn own_mark(&mut self, how: How, class: u16, name: Sym, at: u32) -> Option<Sym> {
        if how != How::Own {
            return None;
        }
        let known = &self.out.known;
        let hidden = known.classes[class as usize].hidden(at as usize);
        if hidden.is_none() {
            self.note_lack(class, name, !known.is_shown(class, at));
        }
        hidden
    }

    /// What happens if an object itself doesn't have an attribute.
    pub(crate) fn missing_in_dictionary(&self, asked: &Asked, parts: &Parts) -> Vec<Do> {
        let then = match parts.what {
            What::Has => Do::Return(Say::Bool(false)),
            What::GetOr => Do::Return(parts.last.clone()),
            _ => Do::Say(Say::Call(self.library_name("_no_key"), vec![parts.name.clone()])),
        };
        let mut all = vec![];
        for class in self.classes_by_name(asked.takes[0]).into_iter().filter(|&class| self.has_dictionary(class)) {
            all.push(Do::If(self.test_for(asked.takes[0], class), vec![then.clone()]));
        }
        let kind = Say::Call(Sym::of(Builtin::Named), vec![OBJECT]);
        let args = vec![kind, Say::Text("__dict__".into()), Say::Text(String::new())];
        all.push(Do::Say(Say::Call(self.library_name("_missing"), args)));
        all
    }

    /// Reads `object.__dict__["name"]` with a function that only looks there.
    pub(crate) fn read_own(&mut self, id: ExprId, object: ExprId, name: Sym) -> Ty {
        let ty = self.out.types[object.index()];
        let asked = self.asked_for(What::Get, How::Own, name, vec![ty]);
        self.call_written(id, asked, &[object])
    }

    /// `object.__dict__[name] = value`. Returns whether it is one.
    pub(crate) fn put_own(&mut self, place: ExprId, value: ExprId) -> bool {
        let (object, name, more) = match self.tree[place] {
            Expr::Attribute { object, .. }
                if self.tree.own_attributes.contains(&place)
                    && self.is_asked_first(place, self.out.types[object.index()], "__dict__") =>
            {
                return true;
            }
            Expr::Attribute { object, name } if self.is_only_own(place, false) => {
                (object, Named::Exactly(self.tree.symbols.name(name).into()), None)
            }
            Expr::Item { object, index } if let Some(owner) = self.owner_of(object) => {
                let name = self.possible_names(index);
                let ty = self.value(index);
                let more = matches!(name, Named::Like(_)).then_some(ty);
                if more.is_some() && !self.fit(index, Ty::Str, None) {
                    return true;
                }
                (owner, name, more)
            }
            _ => return false,
        };
        self.value(value);
        let given = self.settle(value);
        let mut types = vec![self.out.types[object.index()]];
        types.extend(more);
        types.push(given);
        let takes = self.taken_by_name(What::Set, &name, &types);
        let asked = Asked { what: What::Set, how: How::Own, name, takes };
        if let Some((function, _)) = self.function_for(asked, self.tree.span(place)) {
            self.out.sets.insert(place, function);
            self.note_call(place, function);
        }
        true
    }

    /// `del object.__dict__[name]`. Returns whether it is one.
    pub(crate) fn delete_own(&mut self, place: ExprId) -> bool {
        match self.tree[place] {
            Expr::Attribute { object, name } if self.tree.own_attributes.contains(&place) && !self.is_behind(name) => {
                let ty = self.out.types[object.index()];
                let asked = self.asked_for(What::Delete, How::Own, name, vec![ty]);
                self.call_written(place, asked, &[object]);
            }
            Expr::Item { object, index } if let Some(owner) = self.owner_of(object) => {
                self.by_name(place, What::Delete, How::Own, &[owner, index]);
            }
            _ => return false,
        }
        self.forget_place(place);
        self.lessons.as_calls.push(self.at);
        true
    }

    /// `object.__dict__.get(name)` and the like
    pub(crate) fn method_of_own(&mut self, id: ExprId, name: Sym, args: &[Arg]) -> Option<Ty> {
        let text = self.tree.symbols.name(name);
        if text == "pop"
            && let Some(ty) = self.take_argument(id, args)
        {
            return Some(ty);
        }
        let owner = self.owner_of(args[0].value)?;
        let is_plain = |arg: &Arg| arg.name.is_none() && !matches!(self.tree[arg.value], Expr::Spread(_));
        let values: Vec<ExprId> = args[1..].iter().map(|arg| arg.value).collect();
        let function = match (text, values.len()) {
            _ if !args[1..].iter().all(is_plain) => None,
            ("get", 1) => Some("_own_get"),
            ("get", 2) => return self.by_name(id, What::GetOr, How::Own, &[owner, values[0], values[1]]),
            ("pop", 1) => Some("_own_pop"),
            ("pop", 2) => Some("_own_pop_or"),
            ("setdefault", 2) => Some("_own_or_new"),
            ("update", 1) if self.is_attributes(self.out.types[values[0].index()]) => Some("_own_update_like"),
            ("update", 1) => Some("_own_update"),
            ("clear", 0) => Some("_own_clear"),
            _ => None,
        };
        let Some(function) = function else {
            let what = format!("`{text}` like this for the attributes of an object is");
            let problem = Diagnostic::unsupported(&what, self.tree.span(id));
            self.report(problem.help("`setattr`, `getattr` and `delattr` work with every name"));
            return Some(Ty::Unknown);
        };
        let mut all = vec![owner];
        all.extend(values);
        self.becomes_library_call_with(id, function, Source::VALUES, &all)
    }
}
