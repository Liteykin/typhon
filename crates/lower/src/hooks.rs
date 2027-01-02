//! Functions that nobody wrote: with them, the runtime asks objects inside of lists and
//! other values how to show them, whether they are equal, their hash, and their order.

use crate::build::Builder;
use crate::forms::Compared;
use crate::shapes::shape_of;
use crate::special::Own;
use crate::text::Piece;
use crate::{Constant, Program};
use typhon_base::Set;
use typhon_check::{Asked, Special, Ty, Types, Use, Waiting};
use typhon_ir::layout::FIELDS;
use typhon_ir::*;
use typhon_syntax::{Builtin, Expr, Like, Sym};

/// One question, and the function that has the answer for a class and all below it.
pub struct Hooked {
    pub hook: Hook,
    pub function: u32,
    /// The shapes of the objects that have an answer.
    pub shapes: Vec<u16>,
    /// The same, and the shapes of the classes above them: an object of one can be one of these.
    near: Set,
    pub class: u16,
    special: Option<Special>,
}

impl Program<'_, '_> {
    /// What the runtime can ask. Only objects that the program makes matter.
    pub(crate) fn find_hooks(&self) -> Vec<Hooked> {
        let classes = &self.checked.known.classes;
        let mut found: Vec<Hooked> = vec![];
        // The runtime prints what an exception says, if nobody catches it.
        let told = Asked { class: Types::EXCEPTION, name: Sym::STR, special: None };
        let told = self.tree.prelude.has_exceptions.then_some(told);
        for &Asked { class, name, special } in self.checked.asked.iter().chain(&told) {
            let hook = match name {
                Sym::REPR => Hook::Show,
                Sym::EQ => Hook::Equal,
                Sym::HASH => Hook::Hash,
                Sym::LT => Hook::Before,
                Sym::STR => Hook::Tell,
                // Only `max` wants to know that, and it asks by itself.
                _ => continue,
            };
            let is_usual = |_: &u32| hook == Hook::Tell && self.checked.known.place_of_open(self.tree).is_none();
            let usual = classes[Types::EXCEPTION as usize % classes.len()].method(Sym::STR).filter(is_usual);
            // Nothing raises an exception if its method can't be reached.
            let is_asked = |method: u32| usual != Some(method) && self.reachable.contains(&method);
            let has_answer = |c: &u16| {
                special.is_some_and(|special| !special.is_partial)
                    || classes[*c as usize].method(name).is_some_and(is_asked)
            };
            let shapes: Vec<u16> = self.made(class).filter(|&s| has_answer(&self.class_of_shape(s))).collect();
            if !shapes.is_empty() {
                let function = self.module() + 1 + found.len() as u32;
                found.push(Hooked { hook, function, near: self.near(&shapes), shapes, class, special });
            }
        }
        let known = &self.checked.known;
        let hook_of = |(class, hook, is_there): (u16, Hook, bool)| is_there.then_some((class, hook));
        let both = |class: u16| {
            let has_del = known.classes[class as usize].method(Sym::DEL).is_some();
            [(class, Hook::Del, has_del), (class, Hook::Weak, known.weak.has(class.into()))]
        };
        let ends: Vec<(u16, Hook)> = self.with_del().flat_map(both).filter_map(hook_of).collect();
        let last = ends.first().map(|&(class, _)| (class, Hook::Last));
        let watches = self.watcher().is_some_and(|watcher| self.reachable.contains(&watcher));
        let signal = watches.then_some((Types::EXCEPTION, Hook::Signal));
        let others = self.stand_ins().into_iter().chain(self.enders()).chain(ends).chain(last).chain(signal);
        for (class, hook) in others {
            let (function, shape) = (self.module() + 1 + found.len() as u32, self.shape_of_class(class).0);
            // The last ones aren't about any objects.
            let shapes = vec![if matches!(hook, Hook::Last | Hook::Signal) { 0 } else { shape }];
            found.push(Hooked { hook, function, near: self.near(&shapes), shapes, class, special: None });
        }
        found
    }

    /// The function that calls those for signals.
    fn watcher(&self) -> Option<u32> {
        let Use::Function(function) = self.checked.scope.get(self.tree.watcher?) else { return None };
        Some(function)
    }

    /// The classes of items that a search for a number, a text or a tuple from a union can find, as they
    /// stand for one.
    fn found_by_value(&self) -> Vec<u16> {
        const NUMBERS: u8 = kind::BOOL | kind::INT | kind::FLOAT;
        let layouts = self.layouts();
        let kinds = |layout: &Layout| match layout {
            Layout::Union(_, types) => types.iter().fold(0, |kinds, &ty| kinds | self.kind_of(ty)),
            _ => 0,
        };
        let sought = layouts.iter().fold(0, |all, layout| all | kinds(layout)) & !kind::OBJECT;
        let sought = if sought & NUMBERS != 0 { sought | NUMBERS } else { sought };
        let item = |layout: &Layout| {
            let (Layout::Dict(item, _) | Layout::Set(item) | Layout::List(item) | Layout::Row(item)) = *layout else {
                return None;
            };
            let inside = shape_of(item).map(|shape| &layouts[shape as usize]);
            self.class_behind(if let Some(Layout::Maybe(sure)) = inside { *sure } else { item })
        };
        let items: Vec<u16> = layouts.iter().filter_map(item).collect();
        let is_item = |class: u16| items.iter().any(|&item| self.checked.known.is_below(class, item));
        let is_sought = |class: u16| self.kind_of(Type::Ref(self.shape_of_class(class))) & sought != 0;
        (0..self.tree.classes.len() as u16).filter(|&class| is_item(class) && is_sought(class)).collect()
    }

    /// The classes whose objects can be equal to something that isn't an object, or that tell it
    /// from `None`, if the runtime can find both in the same place.
    fn stand_ins(&self) -> Vec<(u16, Hook)> {
        let checked = self.checked;
        let hook_of = |class: u16| {
            let code = &checked.known.classes[class as usize];
            match code.plain().filter(|&method| !checked.unused.has(method)) {
                // Nothing asks this of any object.
                Some(method) if !self.reachable.contains(&method) => None,
                Some(_) if let Like::Int { .. } = code.like => Some((class, Hook::Number)),
                Some(plain) if self.whole.signatures[plain as usize].returns == Some(Type::Int) => {
                    Some((class, Hook::Number))
                }
                Some(_) if code.like == Like::Float => Some((class, Hook::Real)),
                Some(_) => Some((class, Hook::Plain)),
                None => None,
            }
        };
        let count = self.tree.classes.len() as u16;
        let mut all: Vec<_> = (0..count).filter_map(hook_of).collect();
        // What stands for something can have an `__eq__` that takes other things too.
        let has_others = |&class: &u16| self.kinds_for_runtime(class).is_some();
        all.extend((0..count).filter(has_others).map(|class| (class, Hook::Others)));
        let has_foreign = |&class: &u16| !self.foreign_versions(class).is_empty();
        all.extend((0..count).filter(has_foreign).map(|class| (class, Hook::Foreign)));
        let layouts = self.layouts();
        let unions = layouts.iter().enumerate().filter(|(_, layout)| matches!(layout, Layout::Union(..)));
        let unions: Vec<usize> = unions.map(|(shape, _)| shape).collect();
        let hashed = if all.is_empty() { vec![] } else { self.hashed_inside() };
        let is_written = |class: u16| checked.known.written.has(class.into());
        if !all.is_empty() && !(unions.is_empty() && hashed.is_empty()) {
            let (reach, _) = crate::shapes::reach(self.checked, layouts);
            // Several classes are there together, below one that stands for all of them.
            let shapes = |class: u16| [class, checked.known.root(class)].map(|class| self.shape_of_class(class).0);
            let is_inside =
                |union: usize, class: u16| shapes(class).iter().any(|&shape| reach[union].has(shape.into()));
            // An object of a class can be one of a class below it, and both have to answer.
            let is_hashed = |class: u16| {
                let root = checked.known.root(class);
                hashed.iter().any(|&other| checked.known.root(other) == root)
            };
            let found = self.found_by_value();
            let is_needed = |class: u16| unions.iter().any(|&union| is_inside(union, class)) || is_hashed(class);
            all.retain(|&(class, hook)| {
                let stands = matches!(hook, Hook::Number | Hook::Real | Hook::Plain);
                is_needed(class) || is_written(class) || stands && found.contains(&class)
            });
            return all;
        }
        all.retain(|&(class, _)| is_written(class));
        all
    }

    /// The classes whose objects can be inside of something that `hash(...)` gets.
    fn hashed_inside(&self) -> Vec<u16> {
        let mut found = vec![];
        for expr in &self.tree.exprs {
            let Expr::Call { callee, args } = *expr else { continue };
            if callee.builtin() == Some(Builtin::Hash) {
                for arg in &self.tree.args[args.range()] {
                    // The code for an object itself asks its class.
                    let ty = self.checked.ty(arg.value);
                    if !matches!(ty, Ty::Class(_)) {
                        self.checked.known.each_class(ty, |class| found.push(class));
                    }
                }
            }
        }
        found
    }

    /// The classes whose objects do something when nobody needs them any more. Generators only do
    /// that if they can stop inside of a `try`.
    fn enders(&self) -> impl Iterator<Item = (u16, Hook)> {
        let known = &self.checked.known;
        let is_quiet = |class: u16| {
            known.waits.get(&class).is_some_and(|waits| waits.kind != Waiting::Coroutine) && !self.errors.catches
        };
        let is_ender = move |&class: &u16| {
            self.checked.made.has(class.into())
                && known.classes[class as usize].method(Sym::GIVE_UP).is_some()
                && !is_quiet(class)
        };
        (0..known.classes.len() as u16).filter(is_ender).map(|class| (class, Hook::End))
    }

    /// The classes of all objects with a `__del__`, or that a weak reference can lead to.
    pub(crate) fn with_del(&self) -> impl Iterator<Item = u16> {
        let known = &self.checked.known;
        (0..known.classes.len() as u16).filter(|&class| self.checked.made.has(class.into()) && known.ends(class))
    }

    /// Whether routines can ask something. Exceptions are only asked when the program stops.
    pub(crate) fn asks(&self) -> bool {
        self.hooks.iter().any(|hooked| hooked.hook != Hook::Tell && !hooked.hook.is_end())
    }

    /// Whether something happens when an object goes away.
    pub fn acts_at_ends(&self) -> bool {
        self.hooks.iter().any(|hooked| hooked.hook.is_end())
    }

    /// Whether the runtime can find objects with an answer in a value.
    pub(crate) fn can_ask(&self, hook: Hook, ty: Type) -> bool {
        self.hooks.iter().any(|hooked| hooked.hook == hook && self.can_reach(hooked, ty))
    }

    /// The same for a class that a type names itself, and not only one above it.
    pub(crate) fn can_ask_itself(&self, hook: Hook, ty: Type) -> bool {
        let (Type::Ref(shape) | Type::Value(shape)) = ty else { return false };
        let inside = &self.shapes.reach[shape.0 as usize];
        let is_there = |hooked: &Hooked| hooked.shapes.iter().any(|&shape| inside.has(shape.into()));
        self.hooks.iter().any(|hooked| hooked.hook == hook && is_there(hooked))
    }

    /// The `__eq__` that somebody wrote for objects of two types, with the classes of both. It can say
    /// that an object isn't equal to itself, which the runtime takes for granted.
    pub(crate) fn equality_of(&self, types: [Type; 2]) -> Option<(Special, [Ty; 2])> {
        let known = &self.checked.known;
        let class = |ty: Type| if let Type::Ref(shape) = ty { self.class_with(shape) } else { None };
        let sides = [class(types[0])?, class(types[1])?];
        let is_for = |hooked: &&Hooked| {
            let is_one = |&side: &u16| known.root(side) == known.root(hooked.class);
            hooked.hook == Hook::Equal && sides.iter().all(is_one)
        };
        let hooked = self.hooks.iter().find(is_for)?;
        let says_bool = |&method: &u32| self.checked.signatures[method as usize].returns == Some(Ty::Bool);
        let methods = self.methods_of(hooked);
        let is_own = methods.iter().all(says_bool) && methods.iter().any(|&method| self.is_written(method));
        hooked.special.filter(|_| is_own).map(|special| (special, sides.map(Ty::Class)))
    }

    /// Whether an `__eq__` can be asked about something in a value so that somebody could notice that,
    /// or in which order it happens.
    pub(crate) fn can_notice_asking(&self, ty: Type) -> bool {
        let Some(shape) = shape_of(ty) else { return false };
        let (known, inside) = (&self.checked.known, &self.shapes.reach[shape as usize]);
        // Several classes are there together, below one that stands for all of them.
        let is_there = |class: u16| [class, known.root(class)].map(|class| self.shape_of_class(class).0.into());
        let method = |class: u16| known.classes[class as usize].method(Sym::EQ);
        (0..self.tree.classes.len() as u16).any(|class| {
            method(class).is_some_and(|method| self.is_written(method) && !self.only_compares_parts(method))
                && is_there(class).iter().any(|&shape| inside.has(shape))
        })
    }

    /// Whether an `__eq__` only compares attributes, and says no to everything that isn't of its class.
    fn only_compares_parts(&self, method: u32) -> bool {
        let class = self.tree.functions[method as usize].class;
        let is_known = |class| matches!(self.forms.compared[class as usize], Compared::Fields(_));
        class.is_some_and(is_known)
            && self.checked.equalities.get(&method).is_none_or(|versions| versions.is_empty())
            && self.checked.strangers.get(&method).is_none_or(|stranger| stranger.is_refused && stranger.open == 0)
    }

    /// Whether a method of the program is asked each time that something needs the hash of a
    /// value. It could print something. A tuple only asks once, and remembers the answer.
    pub(crate) fn is_asked_for_each_hash(&self, ty: Type) -> bool {
        let (Type::Ref(shape) | Type::Value(shape)) = ty else { return false };
        let layout = self.layouts().get(shape.0 as usize);
        layout.is_some_and(|layout| !matches!(layout, Layout::Tuple(_))) && self.can_ask(Hook::Hash, ty)
    }

    pub(crate) fn can_reach(&self, hooked: &Hooked, ty: Type) -> bool {
        let (Type::Ref(shape) | Type::Value(shape)) = ty else { return false };
        let inside = &self.shapes.reach[shape.0 as usize];
        hooked.near.iter().any(|shape| inside.has(shape))
    }

    /// Whether the runtime can ask an `__eq__` about the objects of a type.
    pub(crate) fn answers_whether_equal(&self, ty: Type) -> bool {
        let Type::Ref(shape) = ty else { return false };
        self.hooks.iter().any(|hooked| hooked.hook == Hook::Equal && hooked.near.has(shape.0.into()))
    }

    fn near(&self, shapes: &[u16]) -> Set {
        let mut near = Set::default();
        shapes.iter().for_each(|&shape| near.insert(shape.into()));
        for (class, code) in self.checked.known.classes.iter().enumerate() {
            if code.below.iter().any(|&below| shapes.contains(&self.shape_of_class(below).0)) {
                near.insert(self.shape_of_class(class as u16).0.into());
            }
        }
        near
    }

    /// The shapes that the first object can have which a hook gets.
    pub(crate) fn first_objects(&self, hooked: &Hooked) -> Vec<u16> {
        match hooked.special {
            // It can be the second one that has the method.
            Some(special) if special.is_partial => self.made(hooked.class).collect(),
            _ => hooked.shapes.clone(),
        }
    }

    /// The methods that a hook can call.
    pub(crate) fn methods_of(&self, hooked: &Hooked) -> Vec<u32> {
        let all = |class: u16, name: Sym| self.checked.known.implementations(self.tree, class, name);
        match (hooked.hook, hooked.special) {
            (Hook::Show, _) => all(hooked.class, Sym::REPR),
            (Hook::Tell, _) => all(hooked.class, Sym::STR),
            (Hook::Number | Hook::Plain | Hook::Real, _) => vec![self.checked.known.plain_method(hooked.class)],
            (Hook::Others | Hook::Last, _) => vec![],
            (Hook::Foreign, _) => self.foreign_versions(hooked.class).into_iter().map(|version| version.0).collect(),
            (Hook::Del, _) => self.checked.known.classes[hooked.class as usize].method(Sym::DEL).into_iter().collect(),
            (Hook::Weak, _) => self.checked.known.weak_end.into_iter().collect(),
            (Hook::Signal, _) => self.watcher().into_iter().collect(),
            (Hook::End, _) => {
                self.checked.known.classes[hooked.class as usize].method(Sym::GIVE_UP).into_iter().collect()
            }
            (_, Some(special)) => {
                let other = special.other.map(|(class, name)| all(class, name));
                all(special.class, special.name).into_iter().chain(other.into_iter().flatten()).collect()
            }
            (_, None) => all(hooked.class, Sym::HASH),
        }
    }

    pub(crate) fn signature_of(&self, hooked: &Hooked) -> Signature {
        let object = Type::Ref(self.shape_of_class(hooked.class));
        let (params, returns) = match hooked.hook {
            Hook::Show | Hook::Tell | Hook::Real => (vec![object], Type::Text),
            Hook::Hash | Hook::Number | Hook::Others => (vec![object], Type::Int),
            Hook::Foreign => (vec![object, object], Type::Int),
            Hook::Plain => {
                let method = self.checked.known.plain_method(hooked.class);
                let plain = self.whole.signatures[method as usize].returns;
                (
                    vec![object],
                    match plain {
                        Some(Type::Value(shape)) => Type::Ref(shape),
                        // It starts with the number.
                        Some(Type::Float) => object,
                        plain => plain.expect("it returns something"),
                    },
                )
            }
            Hook::Equal | Hook::Before => (vec![object, object], Type::Bool),
            Hook::End | Hook::Del | Hook::Weak | Hook::Last | Hook::Signal => (vec![object], Type::Bool),
        };
        Signature { params, returns: Some(returns) }
    }

    /// The special function with a number after the module's.
    pub(crate) fn hooked(&self, function: u32) -> Option<&Hooked> {
        self.hooks.get(function.checked_sub(self.module() + 1)? as usize)
    }

    /// The method that compares objects of a type, if the runtime can ask for it too.
    pub(crate) fn asked(&self, class: u16, name: Sym) -> Option<Special> {
        let known = &self.checked.known;
        let root = if name == Sym::EQ { known.root(class) } else { known.root_of_order(class) };
        self.checked.asked.iter().find(|a| (a.class, a.name) == (root, name))?.special
    }

    /// The same where a class stands for all that can be in one place: each class with its own order
    /// that is among them. `sure` is the one that is really meant, if that is known.
    pub(crate) fn all_asked(&self, class: u16, sure: Option<u16>, name: Sym) -> Vec<(u16, Special)> {
        if let Some(class) = sure {
            return self.asked(class, name).map(|special| (class, special)).into_iter().collect();
        }
        let known = &self.checked.known;
        let is_inside = |asked: &&Asked| asked.name == name && known.root(asked.class) == known.root(class);
        self.checked.asked.iter().filter(is_inside).filter_map(|asked| Some((asked.class, asked.special?))).collect()
    }
}

impl Builder<'_, '_, '_> {
    /// The code of a hook.
    pub fn answer_hook(&mut self, hooked: &Hooked, params: &[Val]) {
        let known = &self.program.checked.known;
        let object = Ty::Class(hooked.class);
        let itself = self.unpacked(object, params[0]);
        let answer = match (hooked.hook, hooked.special) {
            (Hook::Equal, Some(special)) if special.is_partial => {
                let other = params[1];
                let test = self.is_none(other, false);
                let there = |b: &mut Self| b.operate(special, itself, other, [object, object]);
                self.either(test, there, |b| b.is_like_none(special.name, (itself, object)))
            }
            (Hook::Others, _) => {
                let kinds = self.program.kinds_for_runtime(hooked.class).expect("that is why it is asked");
                self.int(kinds.into())
            }
            (Hook::Foreign, _) => {
                let shape = self.shape(params[1]);
                let versions = self.program.foreign_versions(hooked.class);
                self.ask_about_foreign((itself, hooked.class), (params[1], shape), &versions)
            }
            (Hook::Del, _) => {
                self.end_object(hooked.class, itself);
                self.constant(Constant::Bool(true))
            }
            (Hook::Weak, _) => {
                let address = self.routine(Routine::PlaceOf, &[itself], Type::Int);
                for function in self.program.methods_of(hooked) {
                    self.call_function(function, &[address]);
                }
                self.constant(Constant::Bool(true))
            }
            (Hook::Last, _) => {
                self.hand_over_variables();
                self.constant(Constant::Bool(true))
            }
            (Hook::Signal, _) => {
                for function in self.program.methods_of(hooked) {
                    self.call_function(function, &[]);
                }
                self.constant(Constant::Bool(true))
            }
            (Hook::End, _) => {
                self.program.methods_of(hooked).into_iter().for_each(|method| {
                    self.call_function(method, &[itself]);
                });
                self.constant(Constant::Bool(true))
            }
            (Hook::Number | Hook::Plain, _) => {
                let method = known.plain_method(hooked.class);
                let is_real = self.program.whole.signatures[method as usize].returns == Some(Type::Float);
                let plain = match is_real {
                    // Its type is the one that the signature has.
                    true => params[0],
                    false => self.call_function(method, &[itself]).expect("it returns something"),
                };
                self.boxed(plain)
            }
            (Hook::Real, _) => {
                let method = known.plain_method(hooked.class);
                let number = self.call_function(method, &[itself]).expect("it returns something");
                self.text_of(vec![Piece::Value(number)])
            }
            (Hook::Show | Hook::Tell, _) => {
                self.own_text(Own { value: itself, ty: object, is_repr: hooked.hook == Hook::Show })
            }
            (Hook::Equal, Some(special))
                if known.shapes().any(|ty| matches!(ty, Ty::Maybe(_)) && known.sure(ty) == object) =>
            {
                // The other one can be `None`.
                let test = self.is_none(params[1], false);
                let there = |b: &mut Self| {
                    let other = b.unpacked(object, params[1]);
                    b.operate(special, itself, other, [object, object])
                };
                self.either(test, there, |b| b.equals_none(special, itself))
            }
            (_, Some(special)) => {
                let other = self.unpacked(object, params[1]);
                self.operate(special, itself, other, [object, object])
            }
            (_, None) => {
                // The runtime doesn't ask those that have no method for it.
                let of = |c: u16| known.classes[c as usize].method(Sym::HASH).unwrap_or(u32::MAX);
                let hash = self.by_class(hooked.class, itself, of, |b, function| match function {
                    u32::MAX => Some(b.int(0)),
                    _ => b.hash_by(function, itself),
                });
                hash.expect("every path has a hash")
            }
        };
        if self.reachable {
            self.end(End::Return(Some(answer)));
        }
    }

    /// Asks the version of an `__eq__` that takes an object, if there is one for its shape.
    fn ask_about_foreign(&mut self, itself: (Val, u16), other: (Val, Val), versions: &[(u32, u16)]) -> Val {
        let Some((&(version, class), rest)) = versions.split_first() else { return self.int(foreign::UNKNOWN.into()) };
        let shapes: Vec<u16> = self.program.made(class).collect();
        let tests: Vec<Val> = shapes
            .into_iter()
            .map(|shape| {
                let shape = self.int(shape.into());
                self.compare_ints(Order::Eq, other.1, shape)
            })
            .collect();
        let is_one = self.combine(Binary::Or, &tests);
        let ask = |b: &mut Self| {
            let object = b.unpacked(Ty::Class(class), other.0);
            let object = b.enter_as(object, class, b.program.whole.signatures[version as usize].params[1]);
            let found = b.answer_of(version, itself, object);
            if !b.program.checked.declines.contains_key(&version) {
                return b.widen(found);
            }
            let test = b.is_none(found, false);
            let there = |b: &mut Self| {
                let found = b.fit(found, Type::Bool);
                b.widen(found)
            };
            b.either(test, there, |b| b.int(foreign::OPEN.into()))
        };
        self.either(is_one, ask, |b| b.ask_about_foreign(itself, other, rest))
    }

    /// A value whose parts are where those of an object would be.
    fn unpacked(&mut self, ty: Ty, object: Val) -> Val {
        let ty = self.program.machine(Some(ty));
        match ty {
            Type::Value(_) => self.emit(Op::Get(object, FIELDS), ty),
            // What a method expects can be a protocol.
            _ if self.f.ty(object) != ty => self.emit(Op::Unary(Unary::Known, object), ty),
            _ => object,
        }
    }

    /// `object == None`, for an object with a method for that.
    fn equals_none(&mut self, special: Special, object: Val) -> Val {
        let checked = self.program.checked;
        let class = special.class;
        let function = checked.known.classes[class as usize].method(Sym::EQ).expect("the checker found it");
        let takes = checked.signatures[function as usize].params.get(1).copied();
        match takes {
            Some(ty @ Ty::Maybe(_)) => {
                let none = self.zero(self.program.machine(Some(ty)));
                let alone = Special { other: None, ..special };
                self.operate(alone, object, none, [Ty::Class(class), ty])
            }
            // It never gets here, because the checker allows no `None` then.
            _ => self.constant(Constant::Bool(false)),
        }
    }
}
