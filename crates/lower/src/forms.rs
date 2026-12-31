//! Which values live on the heap, and which don't have to.
//!
//! In Python everything is an object. But if nobody ever changes one, or asks whether two
//! are the same one, then a copy is as good as the original, and its parts can stay in
//! registers. That goes for tuples, for numbers that can be `None`, and for small classes
//! whose attributes only `__init__` sets.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use typhon_base::Source;
use typhon_check::{Checked, Class, Kind, Origin, Ty, Use};
use typhon_ir::layout::{self, Equality, MOST_PARTS};
use typhon_ir::{Layout, Shape, Type};
use typhon_syntax::{
    Builtin, ClassKind, CompareOp, Expr, ExprId, Function, Like, StmtId, StmtKind, Sym, Tree, UnaryOp,
};

/// An object with more parts than this is cheaper to pass around by its address.
const MOST_FIELDS: usize = 4;
/// The same for a tuple. That leaves room for one more, which says if it is there at all.
const MOST_ITEMS: usize = MOST_PARTS - 1;

/// How each type looks in the machine.
pub struct Forms {
    /// By the number of its shape.
    forms: Vec<Type>,
    pub layouts: Vec<Layout>,
    /// Shapes with a part that is always `None`, and which one: the place in a class or a tuple, 0 for
    /// the items of a list or a set and for the keys of a dictionary, and 1 for its values.
    nothings: HashSet<(u16, u32)>,
    /// What the `__eq__` of each class compares.
    pub compared: Vec<Compared>,
}

/// What an `__eq__` compares.
pub enum Compared {
    /// These attributes of both objects, or all of them if nobody wrote an `__eq__`. Everything is
    /// equal to itself, and nobody notices whether it was asked.
    Fields(Vec<u32>),
    /// Something else.
    Unknown,
}

impl Forms {
    pub fn new(tree: &Tree, checked: &Checked) -> Forms {
        let known = &checked.known;
        let count = known.shapes().count();
        let compared: Vec<Compared> =
            (0..known.classes.len() as u16).map(|class| what_is_compared(tree, checked, class)).collect();
        let methods = same_methods(tree, checked);
        let mut find = Find {
            checked,
            plain: plain_classes(tree, checked, &compared, &methods),
            found: vec![None; count],
            open: vec![],
            inside: vec![],
        };
        let forms = known.shapes().map(|ty| find.form(ty).0).collect();
        let parts = |ty: Ty| match ty {
            Ty::Class(class) => known.classes[class as usize].fields.iter().map(|field| field.ty).collect(),
            Ty::Dict(_) => known.entry(ty).map_or(vec![], |(key, value)| vec![Some(key), Some(value)]),
            Ty::Tuple(_) if let Some(parts) = known.parts(ty) => parts.iter().copied().map(Some).collect(),
            Ty::List(_) | Ty::Set(_) | Ty::Tuple(_) => vec![known.item(ty)],
            _ => vec![],
        };
        let nothings = (0..).zip(known.shapes()).flat_map(|(shape, ty)| {
            let nothings = (0..).zip(parts(ty)).filter(|part| part.1 == Some(Ty::None));
            nothings.map(move |(index, _)| (shape, index))
        });
        let mut all = Forms { forms, layouts: vec![], nothings: nothings.collect(), compared };
        all.share_rows(checked);
        let layout = |ty| match ty {
            Ty::Str => Layout::Text,
            Ty::List(_) if known.kind(ty) == Some(Kind::Tuple) => Layout::Row(all.machine(checked, known.item(ty))),
            Ty::List(_) if known.kind(ty) == Some(Kind::Bytes) => Layout::Row(Type::Byte),
            Ty::List(_) if known.kind(ty) == Some(Kind::ByteArray) => Layout::List(Type::Byte),
            Ty::List(_) => Layout::List(all.machine(checked, known.item(ty))),
            Ty::Dict(_) => {
                let (key, value) = known.entry(ty).expect("this is one");
                Layout::Dict(all.machine(checked, Some(key)), all.machine(checked, Some(value)))
            }
            Ty::Set(_) => Layout::Set(all.machine(checked, known.item(ty))),
            Ty::Maybe(_) => Layout::Maybe(all.machine(checked, Some(known.sure(ty)))),
            Ty::Tuple(_) => {
                let parts = known.parts(ty).unwrap_or_default().iter();
                Layout::Tuple(parts.map(|&ty| all.machine(checked, Some(ty))).collect())
            }
            Ty::Union(_) => {
                let types = known.choices(ty).into_iter().map(|ty| all.machine(checked, Some(ty)));
                Layout::Union(Shape(known.shape(ty).expect("it has one")), types.collect())
            }
            Ty::Function(_) => {
                let (name, root) = ("function".into(), Shape(known.shape(ty).expect("it has one")));
                let equality = if methods.is_empty() { Equality::Identity } else { Equality::Method(0) };
                Layout::Class { name, root, equality, shown: 0, fields: vec![] }
            }
            _ => {
                let Ty::Class(number) = ty else { unreachable!("there are no other shapes") };
                let class = &known.classes[number as usize];
                let root = Shape(known.root_shape(number));
                let fields =
                    class.fields.iter().map(|f| (tree.full_name(f.name).into_owned(), all.machine(checked, f.ty)));
                let of = &tree.classes[number as usize];
                // Named tuples and enums show themselves without the classes around them.
                let is_short = class.like == Like::Tuple || of.members > 0;
                let name = if is_short { tree.name(class.name).into() } else { tree.name_of_class(class.name) };
                let (mut name, fields) = (name.into_owned(), fields.collect());
                // A traceback says where an exception comes from, except for the usual ones.
                if known.is_exception(number) && ![Source::MAIN, Source::PRELUDE].contains(&(of.file as usize)) {
                    name = name_of_class(tree, of);
                }
                let function = class.kind == ClassKind::Function;
                if function && let Some(operator) = tree.functions[of.methods.0 as usize].remarks.operator {
                    name = operator.into();
                }
                let equality = match all.machine(checked, Some(ty)) {
                    _ if let Some(&first) = methods.get(&number) => Equality::Method(first),
                    _ if !class.is_compared_by_value() => Equality::Identity,
                    Type::Value(_) => Equality::Copies,
                    _ if class.like == Like::Tuple => Equality::Tuple,
                    _ => Equality::Parts,
                };
                let is_exit = |class: u16| known.classes[class as usize].name.sym == Sym::SYSTEM_EXIT;
                let is_group = |class: u16| {
                    let of = &tree.classes[class as usize];
                    of.file as usize == Source::FUNCTIONS && tree.name(of.name) == "BaseExceptionGroup"
                };
                let above = || std::iter::successors(Some(number), |&class| known.classes[class as usize].base);
                let shown = match class.shown {
                    _ if known.is_exception(number) && above().any(is_exit) => layout::EXIT,
                    _ if known.is_exception(number)
                        && let Some(group) = above().find(|&class| is_group(class)) =>
                    {
                        // The first one that the library adds to what every exception has.
                        let before = known.classes[group as usize]
                            .base
                            .map_or(0, |base| known.classes[base as usize].fields.len());
                        layout::group_with(before)
                    }
                    _ if class.kind == ClassKind::Function => layout::FUNCTION,
                    None if checked.addresses.contains(&number) => {
                        name = name_of_class(tree, of);
                        layout::ADDRESS
                    }
                    shown => shown.unwrap_or(0),
                };
                Layout::Class { name, root, equality, shown, fields }
            }
        };
        let layouts = known.shapes().map(layout).collect();
        all.layouts = layouts;
        all
    }

    /// Where a `tuple[Animal, ...]` is expected, a `tuple[Dog, ...]` is fine. So those whose
    /// items look the same are one kind of object for the machine.
    fn share_rows(&mut self, checked: &Checked) {
        let known = &checked.known;
        let mut first: Vec<(Type, Type)> = vec![];
        let is_row = |&ty: &Ty| known.kind(ty) == Some(Kind::Tuple) && known.item(ty) != Some(Ty::None);
        for row in known.shapes().filter(is_row) {
            let (own, item) = (self.machine(checked, Some(row)), self.machine(checked, known.item(row)));
            match first.iter().find(|other| other.0 == item) {
                Some(&(_, shared)) => {
                    self.forms.iter_mut().filter(|form| **form == own).for_each(|form| *form = shared);
                }
                None => first.push((item, own)),
            }
        }
    }

    /// Whether a part of an object is always `None`, so that nobody has to look at it.
    pub fn is_nothing(&self, object: Type, part: u32) -> bool {
        matches!(object, Type::Ref(shape) | Type::Value(shape) if self.nothings.contains(&(shape.0, part)))
    }

    /// A variable that is never given a value can lack a type. It is never read either.
    pub fn machine(&self, checked: &Checked, ty: Option<Ty>) -> Type {
        match ty {
            None | Some(Ty::Int) => Type::Int,
            Some(Ty::Float) => Type::Float,
            Some(Ty::Bool) => Type::Bool,
            // The runtime shows and compares it like a text that isn't there.
            Some(Ty::None) => Type::Text,
            Some(ty) => checked.known.shape(ty).map_or(Type::Int, |shape| self.forms[shape as usize]),
        }
    }
}

struct Find<'c> {
    checked: &'c Checked,
    /// The classes whose objects could be plain values.
    plain: Vec<bool>,
    /// The form of each shape and how many parts it has. For a class that is still being
    /// looked at, this is what it is if it contains itself.
    found: Vec<Option<(Type, usize)>>,
    /// The shapes that are being looked at, and those of them that turned out to contain
    /// themselves. One of these can't be in registers.
    open: Vec<u16>,
    inside: Vec<u16>,
}

impl Find<'_> {
    fn form(&mut self, ty: Ty) -> (Type, usize) {
        let known = &self.checked.known;
        let Some(shape) = known.shape(ty) else { return (Type::Int, 1) };
        if known.opened(ty) != ty {
            // Only its name is something else.
            return self.form(known.opened(ty));
        }
        if let (Ty::Maybe(_), sure @ Ty::Union(_)) = (ty, known.sure(ty))
            && known.opened(sure) == sure
        {
            // It says itself whether it is there.
            return self.form(sure);
        }
        if let Some(found) = self.found[shape as usize] {
            self.inside.extend(self.open.contains(&shape).then_some(shape));
            if let Ty::Class(class) = ty {
                // Either this is known, or it contains itself.
                self.plain[class as usize] &= found.0 == Type::Value(Shape(shape));
            }
            return found;
        }
        // A class and everything below it are one kind of object for the machine.
        let on_heap = match ty {
            Ty::Class(class) => known.root_shape(class),
            _ => shape,
        };
        let on_heap = (Type::Ref(Shape(on_heap)), 1);
        if !matches!(ty, Ty::Maybe(_)) {
            self.found[shape as usize] = Some(on_heap);
            self.open.push(shape);
        }
        let as_value = |parts: usize| (Type::Value(Shape(shape)), parts);
        let found = match ty {
            Ty::Class(class) if self.plain[class as usize] => {
                let fields = known.classes[class as usize].fields.iter();
                let parts = fields.map(|f| f.ty.map_or(1, |ty| self.form(ty).1)).sum();
                let fits = (1..=MOST_FIELDS).contains(&parts) && self.plain[class as usize];
                if fits { as_value(parts) } else { on_heap }
            }
            Ty::Tuple(_) => {
                let parts = known.parts(ty).unwrap_or_default().iter().map(|&ty| self.form(ty).1).sum();
                // An empty one would be no value at all, which nobody can return.
                if (1..=MOST_ITEMS).contains(&parts) { as_value(parts) } else { on_heap }
            }
            Ty::Union(_) => {
                // Types with a single part share their places, see `layout::slot`.
                let (mut parts, mut shared) = (1, [0; 3]);
                for ty in known.choices(ty) {
                    match self.form(ty) {
                        (Type::Value(_), own) => parts += own,
                        (Type::Ref(_), _) => shared[0] = 1,
                        (Type::Float, _) => shared[1] = 1,
                        _ => shared[2] = 1,
                    }
                }
                parts += shared.iter().sum::<usize>();
                if parts <= MOST_PARTS { as_value(parts) } else { on_heap }
            }
            Ty::Maybe(_) => match self.form(known.sure(ty)) {
                object @ (Type::Ref(_), _) => object,
                (_, parts) => as_value(1 + parts),
            },
            _ => on_heap,
        };
        self.open.retain(|&open| open != shape);
        let found = if self.inside.contains(&shape) { on_heap } else { found };
        debug_assert!(found.1 <= MOST_PARTS);
        self.found[shape as usize] = Some(found);
        found
    }
}

/// The classes of functions that several places can mention, each with the first one that means the
/// same.
fn same_methods(tree: &Tree, checked: &Checked) -> HashMap<u16, u16> {
    let known = &checked.known;
    let hidden = |class: &u16| {
        let of = &tree.classes[*class as usize];
        let remarks = || &tree.functions[of.methods.0 as usize].remarks;
        of.kind == ClassKind::Function && (remarks().is_hidden || remarks().operator.is_some())
    };
    let origin = |class: u16| match checked.origin(tree, class)? {
        Origin::Method(of, name) => Some(Origin::Method(known.root(of), name)),
        origin => Some(origin),
    };
    let all = 0..known.classes.len() as u16;
    let mut first: Vec<(Origin, u16)> = vec![];
    let mut found = HashMap::new();
    for class in all.clone().filter(hidden) {
        let Some(origin) = origin(class) else { continue };
        let known = first.iter().find(|known| known.0 == origin).map(|known| known.1);
        first.extend(known.is_none().then_some((origin, class)));
        found.insert(class, known.unwrap_or(class));
    }
    // The function itself can be a value too.
    let is_plain = |class: &u16| tree.classes[*class as usize].kind == ClassKind::Function && !hidden(class);
    for class in all.filter(|_| !first.is_empty()).filter(is_plain) {
        let same = origin(class).and_then(|origin| first.iter().find(|known| known.0 == origin));
        found.extend(same.map(|known| (class, known.1)));
    }
    found
}

/// Which classes have objects that nobody changes, and nobody can tell from a copy.
fn plain_classes(tree: &Tree, checked: &Checked, compared: &[Compared], methods: &HashMap<u16, u16>) -> Vec<bool> {
    let known = &checked.known;
    let is_constant = |id: ExprId| match tree[id] {
        Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::NoneValue => true,
        Expr::Unary(UnaryOp::Neg, inner) if matches!(tree[inner], Expr::Float(_)) => true,
        _ => tree.literal_int(id).is_some(),
    };
    let starts_plain = |class: &Class| match class.init {
        _ if class.base.is_some() || !class.below.is_empty() || !class.also.is_empty() => false,
        // It can be in the same place as a function.
        _ if class.method(Sym::CALL).is_some() => false,
        _ if class.kind == ClassKind::Cell => false,
        // It finishes something once, when nobody needs it any more.
        _ if class.method(Sym::GIVE_UP).is_some() => false,
        // This gets the object before it has any attributes.
        _ if class.method(Sym::SET_ATTR).is_some() => false,
        // What a `del` changes has to stay in one place.
        _ if class.fields.iter().any(|field| field.lack.is_some()) => false,
        // It matters when the only one goes away.
        _ if class.method(Sym::DEL).is_some() || class.method(Sym::NEW).is_some() => false,
        // The program shows where it is.
        _ if checked.addresses.iter().any(|&number| std::ptr::eq(class, &known.classes[number as usize])) => false,
        // Two of them can be equal and still not the same.
        _ if class.shown.is_some_and(|shown| usize::from(shown) < class.fields.len()) => false,
        Some(init) => {
            class.fields.iter().all(|f| f.default.is_none_or(is_constant))
                && only_sets(tree, &tree.functions[init as usize])
        }
        None => true,
    };
    let mut plain: Vec<bool> = known.classes.iter().map(starts_plain).collect();
    (0..plain.len()).filter(|&class| known.weak.has(class as u32)).for_each(|class| plain[class] = false);
    // Whoever asks one of these for an item changes it.
    known.gives_items.keys().for_each(|&class| plain[class as usize] = false);
    for (at, stmt) in tree.stmts.iter().enumerate() {
        if let Some(object) = changed_object(tree, stmt.kind)
            && let Ty::Class(class) = checked.ty(object)
        {
            let init = known.classes[class as usize].init.map(|init| &tree.functions[init as usize]);
            let is_own =
                init.is_some_and(|f| (f.body.0.0..f.body.1.0).contains(&(at as u32)) && is_self(tree, f, object));
            plain[class as usize] &= is_own;
        }
    }
    // Without `__eq__`, an object is only equal to itself. And what is inside of something else
    // is always equal to itself, which a method may see differently.
    let is_clear = |number: u16| {
        let mut is_clear = true;
        known.each_class(Ty::Class(number), |inside| {
            is_clear &= matches!(compared[inside as usize], Compared::Fields(_));
        });
        is_clear
    };
    let seen = RefCell::new(HashSet::new());
    let look_at = |plain: &mut Vec<bool>, ty: Ty| {
        if !seen.borrow_mut().insert(ty) {
            return;
        }
        known.each_class(ty, |number| {
            // Most classes aren't plain anyway, and the last question takes longest.
            plain[number as usize] = plain[number as usize]
                && known.classes[number as usize].is_compared_by_value()
                && (ty == Ty::Class(number) || is_clear(number));
        });
    };
    for ty in known.shapes().filter(|&ty| matches!(ty, Ty::Dict(_) | Ty::Set(_))) {
        look_at(&mut plain, known.item(ty).expect("both have keys"));
    }
    let compared = |plain: &mut Vec<bool>, op: CompareOp, left: ExprId, right: ExprId| {
        let types = [checked.ty(left), checked.ty(right)];
        match op {
            CompareOp::Is | CompareOp::IsNot => {
                let sides = types.map(|ty| known.choices(known.sure(ty)));
                if sides.iter().all(|side| side.iter().any(|ty| matches!(ty, Ty::Class(_) | Ty::Function(_)))) {
                    for &ty in sides.iter().flatten() {
                        if let Ty::Function(number) = ty {
                            known.takers[number as usize].iter().for_each(|&class| plain[class as usize] = false);
                        }
                        let Ty::Class(class) = ty else { continue };
                        // The members of an enum are the only objects that it has.
                        plain[class as usize] &= tree.classes[class as usize].members > 0;
                    }
                }
            }
            CompareOp::Eq | CompareOp::Ne | CompareOp::In | CompareOp::NotIn => {
                types.into_iter().for_each(|ty| look_at(plain, ty));
            }
            _ => {}
        }
    };
    for expr in &tree.exprs {
        match *expr {
            Expr::Compare(op, left, right) => compared(&mut plain, op, left, right),
            Expr::Chain(links) => {
                tree.links[links.range()].windows(2).for_each(|w| compared(&mut plain, w[1].0, w[0].1, w[1].1));
            }
            Expr::Method { name, args } => {
                let object = checked.ty(tree.args[args.start as usize].value);
                if matches!((object, tree.symbols.name(name)), (Ty::List(_), "index" | "count" | "remove")) {
                    look_at(&mut plain, object);
                }
            }
            Expr::Call { callee, args } if callee.builtin() == Some(Builtin::Id) => {
                for ty in tree.args[args.range()].iter().flat_map(|arg| known.choices(checked.ty(arg.value))) {
                    if let Ty::Class(class) = ty {
                        plain[class as usize] = false;
                    }
                }
            }
            Expr::Call { callee, args } if callee.builtin() == Some(Builtin::Hash) => {
                for arg in &tree.args[args.range()] {
                    known.each_class(checked.ty(arg.value), |class| {
                        let class_data = &known.classes[class as usize];
                        plain[class as usize] &=
                            class_data.is_compared_by_value() || class_data.method(Sym::HASH).is_some();
                    });
                }
            }
            _ => {}
        }
    }
    // Two methods are equal if they have the same object. What that has inside doesn't matter.
    for &class in methods.keys() {
        let mut open: Vec<Ty> = known.classes[class as usize].fields.iter().filter_map(|field| field.ty).collect();
        let mut unions = vec![];
        while let Some(ty) = open.pop() {
            match ty {
                Ty::Class(class) => plain[class as usize] = false,
                Ty::Maybe(_) => open.push(known.sure(ty)),
                Ty::Tuple(_) => open.extend(known.parts(ty).unwrap_or_default()),
                Ty::Union(_) => known.open_union(ty, &mut unions, &mut open),
                _ => {}
            }
        }
    }
    plain
}

fn what_is_compared(tree: &Tree, checked: &Checked, own: u16) -> Compared {
    let known = &checked.known;
    let class = &known.classes[own as usize];
    let Some(method) = class.method(Sym::EQ) else { return Compared::Fields((0..class.fields.len() as u32).collect()) };
    let method = &tree.functions[method as usize];
    let [this, other] = tree.params(method) else { return Compared::Unknown };
    let (this, other) = (this.name.sym, other.name.sym);
    let part = |id: ExprId, of: Sym| match tree[id] {
        Expr::Attribute { object, name } if matches!(tree[object], Expr::Name(sym) if sym == of) => {
            class.fields.iter().position(|field| field.name.sym == name)
        }
        _ => None,
    };
    let is_own = |id: ExprId| match tree[id] {
        Expr::Name(name) => match checked.scope.get(name) {
            Use::Class(other) => {
                let generic = |class: u16| tree.classes[class as usize].generic;
                known.root(other) == known.root(own) || generic(other).is_some() && generic(other) == generic(own)
            }
            _ => name.builtin().is_none(),
        },
        Expr::Call { callee, .. } => callee.builtin() == Some(Builtin::Type),
        _ => false,
    };
    let mut places = vec![];
    let mut is_test = |id: ExprId| match tree[id] {
        Expr::Compare(CompareOp::Eq, a, b) => {
            let place = part(a, this);
            places.extend(place.map(|place| place as u32));
            place.is_some() && part(b, other) == place
        }
        Expr::Call { callee, args } if callee.builtin() == Some(Builtin::IsInstance) => {
            let classes = tree.args[args.range()][1].value;
            match tree[classes] {
                Expr::Tuple(items) => tree.items[items.range()].iter().any(|&class| is_own(class)),
                _ => is_own(classes),
            }
        }
        _ => false,
    };
    // `if not isinstance(other, …): return NotImplemented`
    let mut is_early = false;
    let is_clear = (method.body.0.0..method.body.1.0).all(|at| match tree[StmtId(at)].kind {
        StmtKind::If { test, .. } => {
            is_early = match tree[test] {
                Expr::Unary(UnaryOp::Not, inner) => !matches!(tree[inner], Expr::Compare(..)) && is_test(inner),
                _ => false,
            };
            is_early
        }
        StmtKind::Return(Some(_)) if core::mem::take(&mut is_early) => true,
        StmtKind::Return(Some(value)) => match tree[value] {
            Expr::And(items) => tree.items[items.range()].iter().all(|&id| is_test(id)),
            _ => is_test(value),
        },
        _ => false,
    });
    if is_clear { Compared::Fields(places) } else { Compared::Unknown }
}

/// The object whose attribute a statement sets.
fn changed_object(tree: &Tree, kind: StmtKind) -> Option<ExprId> {
    let place = match kind {
        StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } => place,
        StmtKind::PutTyped { place, .. } | StmtKind::Change { place, .. } => place,
        _ => return None,
    };
    if let Expr::Attribute { object, .. } = tree[place] { Some(object) } else { None }
}

/// Whether an expression is the first parameter of a method.
fn is_self(tree: &Tree, method: &Function, id: ExprId) -> bool {
    matches!(tree[id], Expr::Name(sym) if tree.params(method).first().is_some_and(|p| p.name.sym == sym))
}

/// Whether an `__init__` does nothing with its object except for setting and reading
/// attributes, and sets none of them in a loop.
fn only_sets(tree: &Tree, init: &Function) -> bool {
    let Some(object) = tree.params(init).first().map(|p| p.name.sym) else { return false };
    let (mut names, mut attributes) = (0, 0);
    for expr in &tree.exprs[init.exprs.0 as usize..init.exprs.1 as usize] {
        match *expr {
            Expr::Name(sym) => names += (sym == object) as u32,
            Expr::Attribute { object, name } if tree.setter(name).is_none() => {
                attributes += is_self(tree, init, object) as u32;
            }
            Expr::Each { target, .. } if target.sym == object => return false,
            _ => {}
        }
    }
    let is_fine = |at: u32| match tree[StmtId(at)].kind {
        StmtKind::While { .. } | StmtKind::For { .. } => {
            let inside: Range<u32> = at + 1..tree[StmtId(at)].end.0;
            inside.into_iter().all(|at| changed_object(tree, tree[StmtId(at)].kind).is_none())
        }
        StmtKind::Try { .. } => false,
        kind => kind.sets().is_none_or(|(target, _)| target.sym != object),
    };
    names == attributes && (init.body.0.0..init.body.1.0).all(is_fine)
}

/// The name of a class with its module, which it can also say itself: `__module__ = "_csv"`.
pub fn name_of_class(tree: &Tree, class: &typhon_syntax::Class) -> String {
    let name = &tree.name_of_class(class.name);
    let own = tree.shared[class.shared.range()].iter().find(|shared| tree.name(shared.name) == "__module__");
    match own.map(|own| tree[own.value]) {
        Some(Expr::Str(module)) => format!("{}.{name}", tree.texts[module as usize]),
        _ => full_name(tree, class.file, name),
    }
}

/// A name with the module that it comes from. What is built in has none.
pub fn full_name(tree: &Tree, file: u32, name: &str) -> String {
    match file as usize {
        Source::MAIN => format!("__main__.{name}"),
        file if file == Source::PRELUDE || Source::is_everywhere(file) => name.into(),
        file => format!("{}.{name}", tree.modules[file]),
    }
}
