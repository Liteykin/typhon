//! What is different for classes with several bases. The parser gave each of them a single one, and
//! made other versions of the classes above it for that, see `Class::copy_of`.

use crate::Ty;
use crate::types::{Field, Member, Types};
use crate::walk::Checker;
use std::collections::HashMap;
use typhon_base::{Diagnostic, listed};
use typhon_syntax::{Arg, Builtin, Expr, ExprId, Item, MethodKind, Sym};

/// What an `__init__` leaves to others: `class Both(A, B)` can call that of `A` and that of `B`,
/// and neither of them has to know about the other one.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Rest {
    /// The attributes that it doesn't set.
    pub unset: Vec<Sym>,
    /// Whether somebody else can see the object before it is complete.
    pub leaks: bool,
}

impl Checker<'_, '_> {
    /// In Python, a data class gives its own defaults to those below it, even where another base
    /// comes later and has other ones.
    pub(crate) fn take_defaults(&mut self, index: usize, of: u16) {
        let known = &mut self.out.known;
        let of = &known.classes[of as usize];
        let fields: Vec<Field> = of.fields[..of.shown.map_or(0, usize::from)].to_vec();
        let own = &mut known.classes[index].fields;
        for field in fields {
            if let Some(same) = own.iter_mut().find(|same| same.name.sym == field.name.sym) {
                (same.name, same.default) = (field.name, field.default);
            }
        }
    }

    /// Whether a class only stands for others below it, unless there are objects of its own.
    fn is_for_others(&self, class: usize) -> bool {
        let of = &self.out.known.classes[class];
        of.copy_of.is_some() || !of.below.is_empty()
    }

    /// Reports that nobody sets an attribute of a class, unless that is up to others.
    pub(crate) fn never_set(&mut self, index: usize, set: usize, problem: Diagnostic) {
        if !self.is_for_others(index) {
            return self.report(problem);
        }
        let class = &mut self.out.known.classes[index];
        let open = class.fields[set..].iter().filter(|field| field.default.is_none());
        let open: Vec<Sym> = open.map(|field| field.name.sym).filter(|name| !class.open.contains(name)).collect();
        class.open.extend(open);
        if class.copy_of.is_none() {
            self.report_if_made(index as u16, problem);
        }
    }

    /// Notes that objects of a class start without an attribute, unless setting it is up to others.
    pub(crate) fn set_late(&mut self, index: usize, name: Sym) {
        if !self.is_for_others(index) {
            return self.note_lack(index as u16, name, true);
        }
        let class = &mut self.out.known.classes[index];
        if !class.open.contains(&name) {
            class.open.push(name);
        }
        if class.copy_of.is_none() {
            self.late_if_made.push((index as u16, name));
        }
    }

    /// The class around this point, if it also has copies for other bases.
    pub(crate) fn class_with_copies(&self) -> Option<u16> {
        let mut at = self.current.filter(|_| self.tree.has_copies)?;
        loop {
            let code = &self.tree.functions[at as usize];
            match (code.inner.and_then(|inner| inner.outer), code.class) {
                (Some(outer), _) => at = outer,
                (None, class) => return class.filter(|&c| self.out.known.copied.has(c)).map(|c| c as u16),
            }
        }
    }

    /// The classes with copies whose own code can run: they or classes below them have objects, or
    /// some code that runs calls it with the name of the class.
    pub(crate) fn used_copied(&self) -> Vec<u16> {
        // Where a class has a copy above it, that is its base.
        let line = |class: u16| std::iter::successors(Some(class), |&at| self.out.known.classes[at as usize].base);
        let mut used: Vec<u16> = vec![];
        for class in (0..self.tree.classes.len() as u16).filter(|&class| self.out.made.has(class.into())) {
            used.extend(line(class).take_while(|above| !used.contains(above)).collect::<Vec<_>>());
        }
        loop {
            let runs = |around: Option<u16>| around.is_none_or(|class| used.contains(&class));
            let is_new = |&(around, class): &(Option<u16>, u16)| runs(around) && !used.contains(&class);
            let Some(&(_, class)) = self.by_name.iter().find(|call| is_new(call)) else { break };
            used.push(class);
        }
        used
    }

    /// Nobody needs the code of a class that only exists as a part of others.
    pub(crate) fn leave_out_copied(&mut self, used: &[u16]) {
        if !self.tree.has_copies {
            return;
        }
        // The copies of `BaseException` have the methods of that class itself.
        let first = if self.tree.prelude.has_exceptions { self.tree.classes[0].methods.1 } else { 0 };
        for function in first..self.tree.functions.len() as u32 {
            self.current = Some(function);
            if self.class_with_copies().is_some_and(|class| !used.contains(&class)) {
                self.out.unused.insert(function);
            }
        }
        self.current = None;
    }

    /// Notes that the code of a class can run without an object that is only one of this class.
    pub(crate) fn runs_by_name(&mut self, class: u16) {
        if self.out.known.copied.has(class.into()) {
            self.by_name.push((self.class_with_copies(), class));
        }
    }

    /// Notes the call of a generic method. Each copy of its class has a version of its own, which
    /// the next look makes for the same types if nobody has asked for it yet.
    pub(crate) fn note_generic(&mut self, id: ExprId, class: u16, function: u32) {
        let known = &self.out.known;
        let first = |of: u16| known.classes[of as usize].copy_of.unwrap_or(of);
        let own = self.tree.functions[function as usize].class.map(|own| own as u16);
        let own = own.filter(|&own| known.copied.has(first(own).into()));
        let Some(own) = own else { return self.note_call(id, function) };
        let line = |class: u16| std::iter::successors(Some(class), |&at| known.classes[at as usize].base);
        let owner = |class: u16| line(class).find(|&above| first(above) == first(own));
        let others = known.family(class).filter_map(|below| Some((below, owner(below)?)));
        let others: Vec<(u16, u16)> = others.filter(|other| other.1 != own).collect();
        let mut all = vec![function];
        for (below, owner) in others {
            let Some(same) = self.same_in_copy(id, function, own, owner) else { continue };
            self.out.alike.insert((below, function), same);
            if !all.contains(&same) {
                all.push(same);
            }
        }
        all.into_iter().for_each(|function| self.note_use(id, function));
    }

    /// The version of a generic method of `own` in another copy of that class.
    fn same_in_copy(&mut self, id: ExprId, function: u32, own: u16, copy: u16) -> Option<u32> {
        let tree = self.tree;
        let Item::Function(written) = tree.generics[tree.functions[function as usize].generic? as usize].item else {
            return None;
        };
        let first = |class: u16| tree.classes[class as usize].methods.0;
        let generic = tree.functions[(written - first(own) + first(copy)) as usize].generic?;
        let types = self.lessons.instances.types(Item::Function(function))?.to_vec();
        match self.instance(self.tree.span(id), generic, types)? {
            Item::Function(same) => Some(same),
            Item::Class(_) => None,
        }
    }

    /// The class whose method `A.method(object)` means, if the object has a copy of `A` above it.
    /// Where different objects can have different ones, that is still `A`, whose code works for
    /// all of them unless it needs to know which class comes next.
    pub(crate) fn meant_by(&mut self, class: u16, name: Sym, args: &[Arg]) -> Option<u16> {
        let object = args.get(1).filter(|arg| arg.name.is_none() && self.tree.has_copies)?;
        if let Expr::Spread(_) = self.tree[object.value] {
            return None;
        }
        self.value(object.value);
        let Ty::Class(of) = self.settle(object.value) else { return None };
        let known = &self.out.known;
        let meant = |of: u16| if self.is_named(of, class) { Some(of) } else { self.base_named(of, class) };
        let first = meant(of)?;
        let function = known.classes[first as usize].method(name)?;
        if !Types::takes_object(self.tree, function) {
            return None;
        }
        if known.family(of).all(|below| meant(below).is_none_or(|one| one == first)) {
            return Some(first);
        }
        let (from, to) = self.tree.functions[function as usize].exprs;
        let is_super = |expr: &Expr| matches!(expr, Expr::Call { callee, .. } if *callee == Sym::of(Builtin::Super));
        if self.tree.exprs[from as usize..to as usize].iter().any(is_super) {
            let what =
                format!("calling `{}` like this for objects with different bases is", self.tree.symbols.name(name));
            let problem = Diagnostic::unsupported(&what, self.member_span(args[0].value, name));
            self.report(problem.help("it uses `super()`, which means another class for each of them"));
        }
        None
    }

    /// Whether a class in a line is what the name of a class means there.
    fn is_named(&self, class: u16, name: u16) -> bool {
        let written = self.out.known.as_written(class);
        class == name || written == name || self.written_number(written) == u32::from(name)
    }

    /// The class in the line above another one that the name of a base means there.
    pub(crate) fn base_named(&self, class: u16, name: u16) -> Option<u16> {
        let known = &self.out.known;
        let base = known.classes[class as usize].base?;
        std::iter::successors(Some(base), |&c| known.classes[c as usize].base).find(|&c| self.is_named(c, name))
    }

    /// The attributes that objects of a class don't have after its `__init__`.
    pub(crate) fn left_to_others(&self, class: u16) -> Vec<Sym> {
        let class = &self.out.known.classes[class as usize];
        let mut all = class.init.and_then(|init| self.rest_of(init)).map_or(vec![], |rest| rest.unset.clone());
        all.extend(&class.open);
        all
    }

    /// What an `__init__` leaves to others. If it comes later, an earlier look knows that.
    pub(crate) fn rest_of(&self, init: u32) -> Option<&Rest> {
        self.inits.get(&init).or_else(|| self.lessons.inits.get(&init))
    }

    /// Every attribute needs a value at the end of an `__init__`. If there are several bases,
    /// another one can set it.
    pub(crate) fn complete_init(&mut self, function: u32) {
        let code = &self.tree.functions[function as usize];
        let (class, span) = (code.class.expect("`__init__` is a method"), self.tree.name_span(code.name));
        const WHEN: &str = "at the end of `__init__`";
        if !self.is_for_others(class as usize) {
            if self.flow.reachable {
                self.check_complete(span, WHEN);
            }
            return;
        }
        let unset: Vec<Sym> = match self.flow.reachable {
            true => self.open_fields().into_iter().map(|name| name.sym).collect(),
            false => vec![],
        };
        let is_whole = unset.is_empty();
        if !is_whole || self.lets_out {
            self.inits.insert(function, Rest { unset, leaks: self.lets_out });
        }
        if !is_whole && self.out.known.classes[class as usize].copy_of.is_none() {
            let Some((class, late, problem)) = self.not_complete(span, WHEN) else { return };
            self.late_if_made.extend(late.into_iter().map(|name| (class, name)));
            problem.into_iter().for_each(|problem| self.report_if_made(class, problem));
        }
    }

    /// Hands on what each `__init__` leaves to others, which those above it in the text need too.
    pub(crate) fn learn_inits(&mut self) {
        let inits: HashMap<u32, Rest> = std::mem::take(&mut self.inits);
        // Without copies of classes, a base always comes first.
        let can_be_later = self.tree.has_copies || !self.tree.generics.is_empty();
        if self.clues.is_none() && can_be_later && inits != self.lessons.inits {
            self.lessons.inits = inits;
            self.lessons.is_new = true;
        }
    }

    /// Looks for what only shows up where several bases come together.
    pub(crate) fn check_several(&mut self) {
        for index in 0..self.tree.classes.len() {
            self.check_data(index);
            self.check_after_built_in(index as u16);
            let known = &self.out.known.classes[index];
            let has_own = known.init.is_some_and(|init| self.tree.functions[init as usize].class == Some(index as u32));
            let Some(base) = known.base.filter(|_| known.copy_of.is_none() && !has_own && known.data.is_none()) else {
                continue;
            };
            let has_value = |name: &Sym| known.fields.iter().any(|f| f.name.sym == *name && f.default.is_some());
            let unset: Vec<Sym> = self.left_to_others(base).into_iter().filter(|name| !has_value(name)).collect();
            let (late, unset): (Vec<Sym>, Vec<Sym>) = unset.into_iter().partition(|&name| self.is_set_somewhere(name));
            self.late_if_made.extend(late.into_iter().map(|name| (index as u16, name)));
            let field = |name: Sym| known.fields.iter().find(|field| field.name.sym == name);
            let Some(first) = unset.first().and_then(|&name| field(name)) else { continue };
            let names: Vec<String> = unset.iter().map(|&name| format!("`{}`", self.tree.symbols.name(name))).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let verb = if unset.len() == 1 { "gets" } else { "get" };
            let class = known.name;
            let title = format!("{} never {verb} a value in `{}`", listed(&names, "and"), self.tree.name(class));
            let problem = Diagnostic::new("E0301", title, self.tree.name_span(class), "");
            let mut problem = problem.also(self.tree.name_span(first.name), "this attribute");
            if let Some(init) = known.init {
                let init = self.tree.name_span(self.tree.functions[init as usize].name);
                problem = problem.also(init, "only this `__init__` runs");
            }
            let help = "call `super().__init__()` there, or write an `__init__` that calls the one of each base";
            self.report_if_made(index as u16, problem.help(help));
        }
    }

    /// Whether a class takes over what `@dataclass` made for one of its bases, but has attributes of
    /// another data class too. Python's methods only know those of the first one.
    pub(crate) fn has_other_data(&self, class: u16) -> bool {
        let known = &self.out.known;
        let mut line = std::iter::successors(Some(class), |&c| known.classes[c as usize].base);
        let Some(data) = line.find(|&c| known.classes[c as usize].data.is_some()) else { return false };
        let of = known.classes[data as usize].copy_of;
        of.is_some_and(|of| known.classes[of as usize].shown != known.classes[data as usize].shown)
    }

    /// Python looks for a method in a built-in type before it looks into the bases after that. Here,
    /// only the class of the library that stands for the type is asked, which doesn't have them all.
    fn check_after_built_in(&mut self, class: u16) {
        let known = &self.out.known;
        let of = &known.classes[class as usize];
        let Some(built_in) = known.built_in_base(class).filter(|_| of.copy_of.is_none()) else { return };
        let base = |class: u16| known.classes[class as usize].base;
        let after: Vec<u16> = std::iter::successors(base(built_in), |&class| base(class)).collect();
        let owner = |method: u32| self.tree.functions[method as usize].class.map(|class| class as u16);
        let plain = self.plain_type(Ty::Class(class));
        let is_hidden = |&&(name, method): &&(Sym, u32)| {
            owner(method).is_some_and(|owner| after.contains(&owner))
                && self.has_as_plain(Ty::Class(class), name)
                && self.has_before_object(plain, name)
        };
        let Some(&(name, method)) = of.methods.iter().find(is_hidden) else { return };
        let plain = known.name(plain);
        let owner = owner(method).map_or(class, |owner| known.classes[owner as usize].copy_of.unwrap_or(owner));
        let owner = known.name(Ty::Class(owner));
        let what = format!("a base with its own `{}` after a `{plain}` is", self.tree.symbols.name(name));
        let problem = Diagnostic::unsupported(&what, self.tree.name_span(of.name));
        let problem = problem.also(self.tree.name_span(self.code_of(method).name), "Python never calls this one there");
        self.report(problem.help(format!("write `{owner}` first if it should be called")));
    }

    fn check_data(&mut self, index: usize) {
        let known = &self.out.known.classes[index];
        if known.copy_of.is_some() || known.data.is_some() || !self.has_other_data(index as u16) {
            return;
        }
        let what = "a class below two data classes that isn't one itself is";
        let problem = Diagnostic::unsupported(what, self.tree.name_span(known.name));
        self.report(problem.help("write `@dataclass` above this one too"));
    }

    /// The type of `super().name`, where that is a property or something that all objects share.
    /// Nothing if there is no such thing.
    pub(crate) fn part_of_base(&mut self, id: ExprId, object: ExprId, name: Sym, class: u16) -> Option<Ty> {
        let base = self.out.known.classes[class as usize].base;
        let member = base.and_then(|base| self.out.known.classes[base as usize].member(name));
        match (member, base) {
            (Some(Member::Method(function)), _)
                if self.tree.functions[function as usize].kind == MethodKind::Property =>
            {
                let code = &self.tree.functions[function as usize];
                if code.remarks.is_abstract && !code.remarks.has_code {
                    let title = format!("`{}` is abstract, so there is nothing to read", self.tree.name(code.name));
                    let problem = Diagnostic::new("E0205", title, self.member_span(object, name), "");
                    self.report(problem.also(self.tree.name_span(code.name), "defined here"));
                }
                if self.building.is_some() {
                    self.let_out(self.tree.span(id));
                }
                self.note_call(id, function);
                Some(self.result_of(function, class))
            }
            (Some(Member::Shared(_)), Some(base)) => {
                // Nothing depends on the object.
                self.out.types[object.index()] = Ty::Type(base);
                self.shared(id, object, name)
            }
            _ => {
                let (text, span) = (self.tree.symbols.name(name), self.member_span(object, name));
                let of = self.out.known.name(Ty::Class(class));
                let title = format!("no class that is a base of `{of}` has `{text}`");
                let problem = Diagnostic::new("E0303", title, span, "");
                self.report(match member {
                    Some(Member::Field(_)) => problem.help(format!("each object has its own, so write `self.{text}`")),
                    _ => problem,
                });
                Some(Ty::Unknown)
            }
        }
    }

    /// The class with type parameters that this one was made from, or the class itself.
    pub(crate) fn written_number(&self, class: u16) -> u32 {
        match self.tree.classes[class as usize].generic.map(|generic| self.tree.generics[generic as usize].item) {
            Some(Item::Class(written)) => written,
            _ => class.into(),
        }
    }
}
