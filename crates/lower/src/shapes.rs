//! What a program's objects look like, and what its functions can do to them.

use crate::Program;
use crate::forms::Forms;
use std::collections::HashMap;
use std::ops::Range;
use typhon_base::{Graph, Set};
use typhon_check::{
    Cast, Checked, Class, DictMethod, Kind, ListMethod, Place, Plain, SetMethod, Start, Ty, Types, Use, Variable,
};
use typhon_ir::{
    ANY_PLACE, FIRST_PLACE, Layout, Loss, Shape, Type, VARIABLES, layout, layout::FIELDS, layout::exception,
};
use typhon_syntax::{BinaryOp, Builtin, ClassKind, Expr, ExprId, MethodKind, StmtId, StmtKind, Sym, Tree};

/// Which attribute of an exception has the places that it came by. Only the runtime looks at that
/// list, so for any list of the program, it is as if it wasn't there.
const TRACE: usize = (exception::TRACE - FIELDS) as usize / 8;

/// What some code can do to objects that others know too.
#[derive(Default, Clone)]
pub struct Effects {
    /// The shapes of the objects that it may take out of an attribute or a list.
    pub releases: Set,
    /// The attributes that it may set, and the kinds of lists that may get longer or
    /// shorter, or get other items (see [`ITEMS`]), by their number. Whatever it releases comes from
    /// one of these places, from [`VARIABLES`], or from [`ANY_PLACE`].
    pub changes: Set,
    /// Lists with a name that may change like that, and what is in `changes` for them.
    pub named: Vec<(Sym, u32)>,
    /// Whether an exception can start in it, see [`StmtKind::can_raise`].
    pub raises: bool,
}

impl Effects {
    fn add(&mut self, other: &Effects) {
        self.releases.add_all(&other.releases);
        self.changes.add_all(&other.changes);
        self.raises |= other.raises;
    }
}

/// A list has two numbers: the first one for its length, and one more than that for an item that is
/// replaced or goes to another place.
pub const ITEMS: u32 = 1;

/// The facts about a program's objects.
pub struct Objects {
    /// The number of the first attribute of each class, and of each kind of list.
    numbers: Vec<u32>,
    /// How many numbers there are.
    count: u32,
    /// What a call of each function can do.
    effects: Vec<Effects>,
    /// For each class, the attributes that have to be `None` before `__init__` runs,
    /// because it gives back what was there when it sets them.
    pub empty: Vec<Vec<u32>>,
    has_properties: bool,
    /// What the program's objects can do when the runtime asks them something.
    pub asked: Effects,
    /// The statements that set a variable in a cell, and the class of that, in their order.
    cells: Vec<(u32, u16)>,
    /// The same for every `:=`. A comprehension has no statement for its own.
    named: Vec<(u32, u16)>,
    /// The statements such as `items *= 2` that can change what a variable has, and the type of that.
    updates: Vec<(u32, Ty)>,
}

impl Objects {
    pub fn new(tree: &Tree, checked: &Checked, forms: &Forms, groups: &[Vec<u32>]) -> Objects {
        let layouts = &forms.layouts;
        let mut next = FIRST_PLACE;
        let known = &checked.known;
        let mut numbers: Vec<u32> = vec![];
        // A list of objects can be read as a list of what they are based on, or of functions. So
        // the lists of a whole family have one number: one that gets longer can be any of them.
        let (functions, mut lists) = (functions(checked), HashMap::new());
        let family = |layout: &Layout| {
            let Layout::List(Type::Ref(Shape(item))) = *layout else { return None };
            let class = (item as usize).checked_sub(1).filter(|&class| class < known.classes.len());
            let Some(class) = class else {
                return (item as usize == layouts.len() - 1 && !functions.is_empty()).then_some(u16::MAX);
            };
            let is_function = known.family(class as u16).any(|class| functions.contains(&(1 + class)));
            Some(if is_function { u16::MAX } else { known.root(class as u16) })
        };
        for (shape, layout) in layouts.iter().enumerate() {
            if let Some(family) = family(layout) {
                let number = *lists.entry(family).or_insert(next);
                next = next.max(number + 1 + ITEMS);
                numbers.push(number);
                continue;
            }
            let class = shape.checked_sub(1).filter(|&class| class < known.classes.len()).map(|class| class as u16);
            if class.is_some_and(|class| known.root(class) != class) {
                numbers.push(ANY_PLACE);
                continue;
            }
            let count = |class: u16| known.classes[class as usize].fields.len();
            let most = class.map_or(layout.fields().len(), |class| known.family(class).map(count).max().unwrap_or(0));
            numbers.push(next);
            next += if let Layout::List(_) = layout { 1 + ITEMS } else { most.max(1) as u32 };
        }
        // An attribute has the same number in every class below the one that adds it.
        for class in 0..known.classes.len() {
            numbers[1 + class] = numbers[1 + known.root(class as u16) as usize];
        }
        let has_properties = tree.functions.iter().any(|f| f.kind == MethodKind::Property);
        let empty = empty_fields(tree, checked, layouts);
        let mut all = Objects {
            numbers,
            count: next,
            effects: vec![],
            empty,
            has_properties,
            asked: Effects::default(),
            cells: vec![],
            named: vec![],
            updates: updates(tree, checked),
        };
        all.cells = cells(tree, checked);
        all.named = named_cells(tree, checked);
        // Text alone has nothing that could change.
        if layouts.len() > 1 {
            let own = tree.functions.iter().map(|f| {
                let mut found = Effects::default();
                let (exprs, stmts) = (f.exprs.0 as usize..f.exprs.1 as usize, f.body.0.0..f.body.1.0);
                all.scan(tree, checked, exprs, stmts, &mut found, |_, _| {});
                // Whoever calls the function knows nothing about its names.
                found.named.drain(..).for_each(|(_, number)| found.changes.insert(number));
                found
            });
            all.effects = own.chain([Effects::default()]).collect();
            for &(generator, class) in &checked.kept_generators {
                // Going on with one changes how far it is, and takes back what it kept.
                let state = all.number(1 + class, crate::kept::STATE);
                all.effects[generator as usize].changes.insert(state);
                all.effects[generator as usize].changes.insert(ANY_PLACE);
            }
            with_calls(&mut all.effects, groups, &checked.calls);
        }
        all
    }

    /// The number of an attribute, or of the length of a list.
    pub fn number(&self, shape: u16, field: u32) -> u32 {
        self.numbers[shape as usize] + field
    }

    /// For each shape, itself and all that its objects can lead to. And the shapes that can
    /// go away in a call of each function.
    pub fn reach(&self, checked: &Checked, layouts: &[Layout]) -> typhon_ir::Shapes {
        let ((reach, circles), known) = (reach(checked, layouts), &checked.known);
        let all = |found: &Effects| {
            let mut shapes = Set::default();
            found.releases.iter().for_each(|shape| shapes.add_all(&reach[shape as usize]));
            Loss { shapes, places: found.changes.clone() }
        };
        let losses = self.effects.iter().map(all).collect();
        let asked = all(&self.asked);
        let raised = Ty::Class(Types::EXCEPTION);
        let raised = checked.known.is_exception(0).then(|| checked.known.shape(raised)).flatten();
        let raised = raised.map_or(Set::default(), |shape| reach[shape as usize].clone());
        let of_union = |(own, layout): (usize, &Layout)| match layout {
            Layout::Union(_, types) => {
                let mut kinds = Set::default();
                types.iter().for_each(|ty| _ = shape_of(*ty).inspect(|&shape| kinds.insert(shape.into())));
                Some((own as u32, kinds))
            }
            _ => None,
        };
        let mut kinds: HashMap<u32, Set> = layouts.iter().enumerate().filter_map(of_union).collect();
        if !known.takers.is_empty() {
            let mut all = Set::default();
            functions(checked).into_iter().for_each(|shape| all.insert(shape.into()));
            kinds.insert(layouts.len() as u32 - 1, all);
        }
        let places = (0..).zip(layouts).map(|(shape, layout)| self.places(checked, layouts, shape, layout)).collect();
        typhon_ir::Shapes { reach, circles, losses, asked, raised, places, kinds, acts: false }
    }

    /// The numbers of everything in an object that can have another object. See
    /// [`typhon_ir::Shapes::places`].
    fn places(&self, checked: &Checked, layouts: &[Layout], shape: u16, layout: &Layout) -> Vec<u32> {
        let known = &checked.known;
        let class = shape.checked_sub(1).filter(|&class| (class as usize) < known.classes.len());
        if class.is_some_and(|class| known.is_exception(class) || known.is_spread(class)) {
            return vec![];
        }
        match layout {
            Layout::List(_) => vec![self.number(shape, 0), self.number(shape, ITEMS)],
            Layout::Row(_) | Layout::Dict(..) | Layout::Set(_) => vec![self.number(shape, 0)],
            _ => {
                let width = |ty: Type| layout::width(layouts, ty) as usize;
                let of = |(index, ty)| std::iter::repeat_n(self.number(shape, index), width(ty));
                (0..).zip(layout.fields()).flat_map(of).collect()
            }
        }
    }

    /// The numbers of everything that can change.
    pub fn all(&self) -> Set {
        let mut all = Set::default();
        (ANY_PLACE..self.count).for_each(|number| all.insert(number));
        all
    }

    /// Adds a function that goes on with this generator.
    pub fn add_step(&mut self, generator: u32) {
        let own = self.effects[generator as usize].clone();
        self.effects.push(own);
    }

    /// Adds a function that the runtime calls, which calls these methods.
    pub fn add_hook(&mut self, methods: &[u32]) {
        if self.effects.is_empty() {
            return;
        }
        let mut whole = Effects::default();
        methods.iter().for_each(|&method| whole.add(&self.effects[method as usize]));
        self.asked.add(&whole);
        self.effects.push(whole);
    }

    /// Any call can let go of an object that does something then.
    pub fn end_anywhere(&mut self) {
        self.effects.iter_mut().for_each(|effects| effects.add(&self.asked));
    }

    /// Whether a call of a function can end in a `raise`.
    pub fn raises(&self, function: u32) -> bool {
        self.effects.get(function as usize).is_some_and(|found| found.raises)
    }

    pub fn changes(&self, function: u32) -> &Set {
        &self.effects[function as usize].changes
    }

    /// Adds what the code in a stretch of expressions and statements does itself, and calls
    /// `each_call` with the functions that it calls.
    fn scan(
        &self,
        tree: &Tree,
        checked: &Checked,
        exprs: Range<usize>,
        stmts: Range<u32>,
        found: &mut Effects,
        each_call: impl Fn(&mut Effects, u32),
    ) {
        let known = &checked.known;

        let any_method = |found: &mut Effects, class: u16, name: Sym| {
            known.implementations(tree, class, name).into_iter().for_each(|function| each_call(found, function));
        };
        // A class and all below it are one kind of object.
        let shape_of = |ty: Ty| match ty {
            Ty::Class(class) => Some(known.root_shape(class)),
            ty => known.shape(ty),
        };
        let release = |found: &mut Effects, ty: Option<Ty>| {
            _ = ty.and_then(shape_of).inspect(|&shape| found.releases.insert(shape.into()));
        };
        // The same for one from a place that isn't a part of an object with a known number.
        let release_from = |found: &mut Effects, place: u32, ty: Option<Ty>| {
            release(found, ty);
            _ = ty.and_then(shape_of).inspect(|_| found.changes.insert(place));
        };
        let change = |found: &mut Effects, name: Option<Sym>, list: Ty, what: u32| {
            let number = known.shape(list).map(|shape| self.number(shape, what));
            match name {
                Some(name) => found.named.extend(number.map(|number| (name, number))),
                None => _ = number.inspect(|&number| found.changes.insert(number)),
            }
        };
        let resize = |found: &mut Effects, name: Option<Sym>, list: Ty| change(found, name, list, 0);
        let name_of = |id: ExprId| if let Expr::Name(name) = tree[id] { Some(name) } else { None };
        // All that a value can be which has items, also behind an `Any`.
        let containers = |ty: Ty| known.alternatives(ty).into_iter().filter(|&ty| known.kind(ty).is_some());
        let move_entries = |found: &mut Effects, id: ExprId| {
            containers(checked.ty(id))
                .filter(|ty| matches!(ty, Ty::Dict(_)))
                .for_each(|dict| resize(found, name_of(id), dict));
        };
        // Items and keys can lose their place, and so can the values of a dictionary.
        let lose = |found: &mut Effects, ty: Ty, items: bool, values: bool| {
            release(found, known.item(ty).filter(|_| items));
            release(found, known.entry(ty).map(|(_, value)| value).filter(|_| values));
        };
        // Only one operator just adds something, and a key that is there already gets another value. All
        // others can take something out: `items *= 0` empties a list.
        let update = |found: &mut Effects, name: Option<Sym>, ty: Ty, op: BinaryOp| {
            for ty in containers(ty) {
                resize(found, name, ty);
                let adds = if let Ty::List(_) = ty { BinaryOp::Add } else { BinaryOp::Or };
                lose(found, ty, op != adds, true);
            }
        };
        let has_properties = self.has_properties;
        let has_specials = !checked.specials.is_empty() || !checked.helpers.is_empty();
        let own = |found: &mut Effects, id: ExprId, names: &[Sym]| {
            if let Some(class) = known.class_number(checked.ty(id)) {
                names.iter().for_each(|&name| any_method(found, class, name));
            }
        };
        let operator = |found: &mut Effects, place: Place| {
            if let Some(special) = checked.special(place) {
                any_method(found, special.class, special.name);
                special.other.inspect(|&(class, name)| any_method(found, class, name));
            }
            if let Some(helper) = checked.helpers.get(&place) {
                each_call(found, helper.function);
            }
        };
        for id in exprs.clone().map(ExprId::new) {
            let expr = &tree[id];
            if let Some(iteration) = checked.iterators.get(&id) {
                match iteration.start {
                    Start::Method(class, name) => any_method(found, class, name),
                    Start::By(function) => each_call(found, function),
                }
                iteration.by.inspect(|&by| any_method(found, by, Sym::NEXT));
            }
            if has_specials {
                operator(found, Place::Whole(id));
                operator(found, Place::Compared(id));
                operator(found, Place::Changed(id));
                operator(found, Place::Stored(id));
            }
            match checked.plain.get(&id) {
                Some(&(Plain::By(function) | Plain::Instead(function), _)) => each_call(found, function),
                Some(&(Plain::Asked(name), Ty::Class(class))) => any_method(found, class, name),
                Some(&(_, ty)) => {
                    let all = known.alternatives(ty).into_iter();
                    let classes = all.filter_map(|ty| if let Ty::Class(class) = ty { Some(class) } else { None });
                    let methods = classes.filter_map(|class| known.method_for(class, checked.ty(id)));
                    methods.for_each(|method| each_call(found, method));
                }
                None => {}
            }
            if let (true, Some(held)) = (checked.held.contains_key(&id), known.held) {
                each_call(found, held.maker);
            }
            if let Some(&function) = checked.makes.get(&id) {
                each_call(found, function);
            }
            if let Some(Cast { found: before, other }) = checked.casts.get(&id) {
                other.iter().for_each(|&(function, _)| each_call(found, function));
                let mut classes = checked.stand_ins(*before, checked.ty(id));
                classes.retain(|class| other.is_some() || checked.taken_plain.contains(class));
                classes.into_iter().for_each(|class| each_call(found, known.plain_method(class)));
            }
            // It can be a condition.
            own(found, id, &[Sym::BOOL, Sym::LEN]);
            match checked.called.get(&id) {
                Some(&Ty::Class(class)) => any_method(found, class, Sym::CALL),
                Some(&Ty::Function(number)) => {
                    let callees = known.takers[number as usize].iter().filter_map(|&class| known.callee(class));
                    callees.for_each(|callee| each_call(found, callee.function));
                }
                Some(&ty @ (Ty::Union(_) | Ty::Maybe(_))) => {
                    let args = tree.given_in(id);
                    for ty in known.alternatives(ty) {
                        known
                            .unclear_callees(tree, ty, args)
                            .into_iter()
                            .for_each(|function| each_call(found, function));
                    }
                }
                _ => {}
            }
            match *expr {
                Expr::Call { callee, args } => match checked.scope.get(callee) {
                    Use::Function(function) => {
                        each_call(found, function);
                        let callee = &tree.functions[function as usize];
                        if !callee.remarks.is_native {
                            continue;
                        }
                        let into = match tree.name(callee.name) {
                            name @ ("Take" | "Put") => {
                                let list = tree.args[args.start as usize].value;
                                change(found, name_of(list), checked.ty(list), ITEMS);
                                lose(found, checked.ty(list), name == "Take", false);
                                continue;
                            }
                            "JsonRead" | "JsonGoesOn" | "JsonTake" | "PickleRead" | "PatternUnpack" => &[1][..],
                            "PatternRead" => &[2],
                            "PatternTake" => &[5],
                            "JsonParts" => &[3, 4],
                            _ => &[],
                        };
                        for &into in into {
                            let into = tree.args[args.range()][into].value;
                            resize(found, name_of(into), checked.ty(into));
                        }
                    }
                    Use::Builtin(_)
                        if tree.args[args.range()]
                            .iter()
                            .any(|a| known.class_number(checked.ty(a.value)).is_some()) =>
                    {
                        for arg in &tree.args[args.range()] {
                            own(found, arg.value, &[Sym::STR, Sym::REPR, Sym::ABS, Sym::INT, Sym::FLOAT, Sym::NEXT]);
                            // What `print` calls for its `file`.
                            if let (Some(_), Ty::Class(class)) = (arg.name, checked.ty(arg.value)) {
                                for name in ["write", "flush"] {
                                    let method = known.method_called(tree, class, name);
                                    method.inspect(|&(name, _)| any_method(found, class, name));
                                }
                            }
                        }
                    }
                    Use::Builtin(builtin) if !matches!(builtin, Builtin::Len | Builtin::Print) => {
                        tree.args[args.range()].iter().for_each(|arg| move_entries(found, arg.value));
                    }
                    // It sets the attributes of a new object, so there is nothing to release.
                    Use::Class(class) if known.takes_anything(class) => {}
                    Use::Class(number) => {
                        let class = &known.classes[number as usize];
                        class.init.or(class.method(Sym::POST_INIT)).inspect(|&init| each_call(found, init));
                        checked.inits.get(&(id, number)).inspect(|&&init| each_call(found, init));
                        checked.starts.get(&(id, number)).inspect(|start| each_call(found, start.0));
                        let makes = |f: &typhon_check::Field| match tree[f.default?] {
                            Expr::Call { callee, .. } => match checked.scope.get(callee) {
                                Use::Function(function) => Some(function),
                                _ => None,
                            },
                            _ => None,
                        };
                        class.fields.iter().filter_map(makes).for_each(|function| each_call(found, function));
                    }
                    _ => {}
                },
                Expr::Attribute { .. } | Expr::Method { .. } if let Some(asked) = checked.by_class.get(&id) => {
                    asked.functions.iter().chain(&asked.other).for_each(|&function| each_call(found, function));
                }
                Expr::Attribute { object, name } if has_properties => {
                    if let Ty::Class(class) = checked.ty(object)
                        && known.classes[class as usize].method(name).is_some()
                    {
                        any_method(found, class, name);
                    } else if let Ty::Super(class) = checked.ty(object) {
                        known.property_above(class, name).inspect(|&function| each_call(found, function));
                    }
                }
                Expr::Unary(_, inner) => own(found, inner, &[Sym::NEG, Sym::POS, Sym::INVERT]),
                Expr::Item { object, index } => own(found, object, &[checked.get_item(index)]),
                Expr::Show { value, .. } => own(found, value, &[Sym::STR, Sym::REPR]),
                // A loop over a dictionary can move its entries.
                Expr::Each { items, .. } => move_entries(found, items),
                Expr::Method { name, args } => {
                    let of = tree.args[args.start as usize].value;
                    let object = checked.ty(of);
                    if let Ty::Class(class) = object {
                        any_method(found, class, name);
                        if known.classes[class as usize].replaces(name) {
                            any_method(found, class, Sym::POST_INIT);
                        }
                    } else if let Ty::Type(class) | Ty::Super(class) = object {
                        let is_super = matches!(object, Ty::Super(_));
                        let class = if is_super { known.classes[class as usize].base } else { Some(class) };
                        let version = class.and_then(|class| checked.inits.get(&(id, class)));
                        version.inspect(|&&init| each_call(found, init));
                        if let Some(class) = class.map(|class| &known.classes[class as usize]) {
                            let init = if name == Sym::DUNDER_INIT { class.init } else { class.method(name) };
                            init.inspect(|&function| each_call(found, function));
                            if name == Sym::DUNDER_INIT && class.init.is_none() {
                                // It sets the attributes right there.
                                class.fields.iter().for_each(|f| release_from(found, ANY_PLACE, f.ty));
                                class.method(Sym::POST_INIT).inspect(|&function| each_call(found, function));
                            }
                        }
                    } else {
                        let text = tree.symbols.name(name);
                        for ty in containers(object) {
                            let (resizes, items, values) = match ty {
                                Ty::Dict(_) => {
                                    let is = |what: fn(DictMethod) -> bool| DictMethod::named(text).is_some_and(what);
                                    // A loop over a dictionary can move its entries.
                                    let moves = matches!(text, "keys" | "values" | "items");
                                    let changes = moves || is(DictMethod::changes);
                                    (changes, is(DictMethod::removes_keys), is(DictMethod::removes_values))
                                }
                                Ty::Set(_) => {
                                    let is = |what: fn(SetMethod) -> bool| SetMethod::named(text).is_some_and(what);
                                    (is(SetMethod::changes), is(SetMethod::removes), false)
                                }
                                _ => {
                                    let Some(method) = ListMethod::named(text) else { continue };
                                    if matches!(method, ListMethod::Reverse | ListMethod::Sort) {
                                        change(found, name_of(of), ty, ITEMS);
                                    }
                                    let takes =
                                        matches!(method, ListMethod::Pop | ListMethod::Clear | ListMethod::Remove);
                                    (method.resizes(), takes, false)
                                }
                            };
                            if resizes {
                                resize(found, name_of(of), ty);
                            }
                            lose(found, ty, items, values);
                        }
                    }
                }
                _ => {}
            }
        }
        let within = |cells: &[(u32, u16)], start: u32, end: u32| {
            let place = |at: u32| cells.partition_point(|cell| cell.0 < at);
            cells[place(start)..place(end)].to_vec()
        };
        let mut set = within(&self.cells, stmts.start, stmts.end);
        set.extend(within(&self.named, exprs.start as u32, exprs.end as u32));
        for (_, class) in set {
            let shape = known.root_shape(class);
            (0..2).for_each(|index| found.changes.insert(self.number(shape, index)));
            release(found, known.classes[class as usize].fields[0].ty);
        }
        for at in stmts {
            if let StmtKind::Global(name) = tree[StmtId(at)].kind
                && let Use::Global(number) = checked.scope.get(name.sym)
            {
                release_from(found, VARIABLES, checked.module[number as usize].ty);
                continue;
            }
            found.raises |= tree[StmtId(at)].kind.can_raise();
            if let StmtKind::Raise { value: Some(value), .. } = tree[StmtId(at)].kind
                && let Ty::Type(class) = checked.ty(value)
            {
                known.classes[class as usize].init.inspect(|&init| each_call(found, init));
            }
            // An exception that goes away is like an object that only this function had: whoever
            // called has nothing on loan from it.
            if let StmtKind::Raise { .. } | StmtKind::Try { .. } | StmtKind::Except { .. } = tree[StmtId(at)].kind {
                continue;
            }
            if let StmtKind::For { items, .. } = tree[StmtId(at)].kind {
                move_entries(found, items);
                continue;
            }
            let kind = tree[StmtId(at)].kind;
            let place = match kind {
                StmtKind::Delete(place)
                | StmtKind::Put { place, .. }
                | StmtKind::PutSame { place, .. }
                | StmtKind::PutTyped { place, .. } => place,
                StmtKind::Change { place, op, .. } => {
                    update(found, None, checked.ty(place), op);
                    place
                }
                StmtKind::Update { target, op, .. } => {
                    if let Ok(place) = self.updates.binary_search_by_key(&at, |update| update.0) {
                        update(found, Some(target.sym), self.updates[place].1, op);
                    }
                    continue;
                }
                _ => continue,
            };
            // `place += items` for a list leaves the same list there.
            let stays = matches!(kind, StmtKind::Change { .. })
                && matches!(known.kind(checked.ty(place)), Some(Kind::List | Kind::ByteArray));
            if let Expr::Item { object, index } = tree[place] {
                let resizes = matches!(kind, StmtKind::Delete(_)) || checked.is_slice(tree, index);
                for ty in containers(checked.ty(object)) {
                    if resizes || matches!(ty, Ty::Dict(_)) {
                        resize(found, name_of(object), ty);
                    }
                    if stays {
                        continue;
                    }
                    if let Ty::List(_) = ty {
                        change(found, name_of(object), ty, ITEMS);
                    }
                    // Another value for a key leaves the key where it is.
                    lose(found, ty, resizes || !matches!(ty, Ty::Dict(_)), true);
                }
            }
            [&checked.gets, &checked.sets, &checked.notes]
                .into_iter()
                .filter_map(|all| all.get(&place))
                .for_each(|&f| each_call(found, f));
            if let Expr::Item { object, index } = tree[place] {
                let names = [Sym::GET_ITEM, Sym::SET_ITEM, Sym::DELETE_ITEM];
                own(found, object, &names.map(|name| checked.item_method(index, name)));
            }
            if let Expr::Attribute { object, name } = tree[place] {
                tree.setter(name).inspect(|&setter| own(found, object, &[setter]));
            }
            // The first value of an attribute takes nothing away, and nobody has looked at that place yet.
            if stays || checked.first_sets.contains(&place) {
                continue;
            }
            if !matches!(tree[place], Expr::Attribute { .. }) {
                let is_known = |object: ExprId| matches!(checked.ty(object), Ty::List(_) | Ty::Dict(_));
                match tree[place] {
                    Expr::Item { object, .. } if is_known(object) => release(found, Some(checked.ty(place))),
                    _ => release_from(found, ANY_PLACE, Some(checked.ty(place))),
                }
            }
            if let Expr::Attribute { object, name } = tree[place] {
                let (shape, class) = (known.shape(checked.ty(object)), known.class_number(checked.ty(object)));
                let fields = class.map_or(&[][..], |class| &known.classes[class as usize].fields);
                let index = fields.iter().position(|f| f.name.sym == name);
                if index != Some(TRACE) || !class.is_some_and(|class| known.is_exception(class)) {
                    release(found, Some(checked.ty(place)));
                }
                if shape.is_none() || index.is_none() {
                    release_from(found, ANY_PLACE, Some(checked.ty(place)));
                }
                if let (Some(shape), Some(index)) = (shape, index) {
                    let index = index as u32;
                    found.changes.insert(self.number(shape, index));
                    let class = class.expect("it has this attribute");
                    if known.can_lack(class, index) {
                        let lacks =
                            known.family(class).filter_map(|part| Some((part, known.lack_in(class, index, part)?)));
                        for (part, lack) in lacks {
                            found.changes.insert(self.number(known.shape(Ty::Class(part)).unwrap_or(shape), lack.at));
                        }
                    }
                    if known.is_spread(class) {
                        for (_, index) in known.places_of(class, index) {
                            found.changes.insert(self.number(shape, index));
                        }
                    }
                }
            }
        }
    }
}

impl Program<'_, '_> {
    /// What a stretch of code may do, with all it calls.
    pub fn effects_in(&self, exprs: Range<usize>, stmts: Range<u32>) -> Effects {
        let mut found = Effects::default();
        if self.layouts().len() > 1 {
            let call = |found: &mut Effects, callee: u32| found.changes.add_all(self.objects.changes(callee));
            self.objects.scan(self.tree, self.checked, exprs, stmts, &mut found, call);
            found.add(&self.objects.asked);
        }
        found
    }
}

/// The statements that set variables which functions share.
fn cells(tree: &Tree, checked: &Checked) -> Vec<(u32, u16)> {
    let mut found = vec![];
    for (function, variables) in tree.functions.iter().zip(&checked.functions) {
        if variables.iter().all(|variable| variable.cell.is_none()) {
            continue;
        }
        let mut at = function.body.0;
        while at < function.body.1 {
            let kind = tree[at].kind;
            let name = kind.sets().map(|(name, _)| name.sym);
            let cell = variables.iter().find(|v| Some(v.name().sym) == name).and_then(|variable| variable.cell);
            found.extend(cell.map(|class| (at.0, class as u16)));
            at = if let StmtKind::Def(_) = kind { tree[at].end } else { StmtId(at.0 + 1) };
        }
    }
    found.sort_unstable();
    found
}

/// Every `variable op= value` for something that such an operator changes itself, in their order.
fn updates(tree: &Tree, checked: &Checked) -> Vec<(u32, Ty)> {
    let mut found = vec![];
    let mut of = |stmts: Range<u32>, variables: &[Variable]| {
        let mut at = StmtId(stmts.start);
        while at.0 < stmts.end {
            let kind = tree[at].kind;
            if let StmtKind::Update { target, .. } = kind {
                let own = variables.iter().find(|variable| variable.sym == target.sym);
                let variable = own.or_else(|| match checked.scope.get(target.sym) {
                    Use::Global(number) => Some(&checked.module[number as usize]),
                    _ => None,
                });
                let ty = variable.and_then(|variable| variable.ty).unwrap_or(Ty::Unknown);
                if checked.known.alternatives(ty).into_iter().any(|ty| checked.known.kind(ty).is_some()) {
                    found.push((at.0, ty));
                }
            }
            at = if let StmtKind::Def(_) = kind { tree[at].end } else { StmtId(at.0 + 1) };
        }
    };
    of(0..tree.stmts.len() as u32, &[]);
    for (function, variables) in tree.functions.iter().zip(&checked.functions) {
        of(function.body.0.0..function.body.1.0, variables);
    }
    found.sort_unstable_by_key(|update| update.0);
    found
}

/// Every `:=` for a variable that functions share.
fn named_cells(tree: &Tree, checked: &Checked) -> Vec<(u32, u16)> {
    let mut found = vec![];
    for (function, variables) in tree.functions.iter().zip(&checked.functions) {
        for id in tree.named_in(function.exprs.0 as usize, function.exprs.1 as usize) {
            // One of a function inside only makes this careful.
            let name = tree.named_by(id).0.sym;
            let cell = variables.iter().find(|v| v.name().sym == name).and_then(|variable| variable.cell);
            found.extend(cell.map(|class| (id.index() as u32, class as u16)));
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

pub(crate) fn shape_of(ty: Type) -> Option<u16> {
    if let Type::Ref(shape) | Type::Value(shape) = ty { Some(shape.0) } else { None }
}

/// What can be behind the shape that all functions have in common: any function, and any object
/// with a `__call__` that is used as one.
fn functions(checked: &Checked) -> Vec<u16> {
    let known = &checked.known;
    if known.takers.is_empty() {
        return vec![];
    }
    let shape = |class: u16| match known.classes[class as usize].kind {
        ClassKind::Function => Some(1 + class),
        _ => known.takers.iter().flatten().any(|&taker| taker == class).then(|| known.root_shape(class)),
    };
    (0..known.classes.len() as u16).filter_map(shape).collect()
}

/// Also returns the shapes that lead to themselves.
pub(crate) fn reach(checked: &Checked, layouts: &[Layout]) -> (Vec<Set>, Set) {
    let functions = functions(checked);
    let parts = |shape: u16| -> Vec<u16> {
        let of = |shape: usize| {
            let class = shape.checked_sub(1).filter(|&class| class < checked.known.classes.len());
            let hidden = class.filter(|&class| checked.known.is_exception(class as u16)).map(|_| TRACE);
            let all = layouts[shape].contents().into_iter().enumerate();
            all.filter(move |part| Some(part.0) != hidden).filter_map(|part| shape_of(part.1))
        };
        if shape as usize + 1 == layouts.len() && !checked.known.takers.is_empty() {
            return functions.clone();
        }
        let class = (shape as usize).checked_sub(1).filter(|&class| class < checked.known.classes.len());
        let below = class.map(|class| &checked.known.classes[class].below).into_iter().flatten();
        of(shape.into()).chain(below.flat_map(|&class| of(1 + class as usize))).collect()
    };
    let parts: Vec<Vec<u16>> = (0..layouts.len() as u16).map(parts).collect();
    let from = |start: u16| {
        let (mut all, mut open) = (Set::default(), vec![start]);
        while let Some(shape) = open.pop() {
            if !all.has(shape.into()) {
                all.insert(shape.into());
                open.extend(&parts[shape as usize]);
            }
        }
        all
    };
    let all: Vec<Set> = (0..layouts.len() as u16).map(from).collect();
    let mut circles = Set::default();
    let leads_back = |shape: &u16| parts[*shape as usize].iter().any(|&part| all[part as usize].has((*shape).into()));
    (0..layouts.len() as u16).filter(leads_back).for_each(|shape| circles.insert(shape.into()));
    (all, circles)
}

/// Adds to each function what the functions do that it calls. A group calls each other, and
/// comes after everything else that it calls.
fn with_calls(all: &mut [Effects], groups: &[Vec<u32>], calls: &Graph) {
    for group in groups {
        let mut whole = Effects::default();
        let mut add = |f: u32| whole.add(&all[f as usize]);
        group.iter().for_each(|&function| {
            add(function);
            calls.calls(function).iter().for_each(|&callee| add(callee));
        });
        group.iter().for_each(|&function| all[function as usize] = whole.clone());
    }
}

/// Whether an object is part of a value, or the value itself.
pub fn holds_objects(layouts: &[Layout], ty: Type) -> bool {
    match ty {
        Type::Ref(_) => true,
        Type::Value(shape) => layouts[shape.0 as usize].fields().iter().any(|&ty| holds_objects(layouts, ty)),
        _ => false,
    }
}

/// For each class, its attributes with objects that `__init__` may set more than once.
fn empty_fields(tree: &Tree, checked: &Checked, layouts: &[Layout]) -> Vec<Vec<u32>> {
    let known = &checked.known;
    let of_class = |(class, layout): (&Class, &Layout)| {
        let (Some(_), Layout::Class { fields, .. }) = (class.init, layout) else { return vec![] };
        let set_once = |place: ExprId| match tree[place] {
            Expr::Attribute { name, .. } if checked.first_sets.contains(&place) => Some(name),
            _ => None,
        };
        // Each `__init__` that can run for it: its own, and those of its bases.
        let mut inits = vec![];
        let mut next = Some(class);
        while let Some(class) = next {
            inits.extend(class.init.filter(|init| !inits.contains(init)));
            next = class.base.map(|base| &known.classes[base as usize]);
        }
        let bodies = inits.into_iter().map(|init| tree.functions[init as usize].body);
        let places = bodies.flat_map(|body| body.0.0..body.1.0).filter_map(|at| match tree[StmtId(at)].kind {
            StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } | StmtKind::PutTyped { place, .. } => {
                set_once(place)
            }
            _ => None,
        });
        let places: Vec<_> = places.collect();
        let is_empty = |i: &usize| {
            let field = &class.fields[*i];
            holds_objects(layouts, fields[*i].1) && field.default.is_none() && !places.contains(&field.name.sym)
        };
        (0..fields.len()).filter(is_empty).map(|i| i as u32).collect()
    };
    // Text comes before the classes.
    checked.known.classes.iter().zip(&layouts[1..]).map(of_class).collect()
}
