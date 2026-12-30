//! Objects that do something before they go away, because their class has a `__del__` or a weak
//! reference can lead to them.
//!
//! CPython counts owners too, so an object ends at the same point there. What functions have in
//! their variables when an exception leaves them stays with the traceback, and so with the
//! exception. When the program ends, Python goes from the variables of the modules to everything
//! that is left, one level after the other.

use crate::objects::Ref;
use crate::{Context, errors, hooks, objects};
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec;
use alloc::vec::Vec;
use typhon_abi::{Hook, Layout};

/// What only programs need that have such objects. The functions are called through
/// pointers, which keeps them out of all other programs.
pub struct Ends {
    /// The objects that haven't ended, by their address.
    waiting: BTreeMap<usize, Waiting>,
    /// How many objects there were so far.
    count: u64,
    /// Whether the last object that ended was complete.
    was_complete: bool,
    /// Which weak references are about to end.
    stage: Stage,
    /// What the functions had in their variables that an exception left, by its address.
    behind: BTreeMap<usize, Vec<Ref>>,
    /// What the variables of the modules have when the program ends.
    last: Vec<Ref>,
    /// Ends an object without an owner. Returns whether it still has none, and what goes away with
    /// it.
    pub end: fn(&mut Context, Ref) -> Option<Vec<Ref>>,
    /// Ends the objects among those that only own each other. Returns whether there were any.
    pub end_circle: fn(&mut Context, &[Ref]) -> bool,
    /// Has to be called for a copy of an object.
    pub made: fn(&mut Context, Ref),
    /// Ends everything that is left.
    pub finish: fn(&mut Context, bool),
}

/// What a weak reference has to know about the end of an object.
#[derive(Clone, Copy)]
enum Stage {
    /// All references to it end, and those who want to know hear about it.
    All,
    /// It is in a cycle, where only the references end whose owners want to know. They hear about it
    /// once the last of these objects is there.
    Told,
    LastTold,
    /// The others end after every `__del__` of the cycle, if that hasn't brought the object back.
    Rest,
}

struct Waiting {
    object: Ref,
    /// How many of these objects there were before it.
    number: u64,
    /// Whether its `__init__` is done.
    is_complete: bool,
    /// Whether its `__del__` has run, and kept the object.
    is_told: bool,
}

impl Context {
    fn ends(&mut self) -> &mut Ends {
        if self.ends.is_none() {
            objects::watch(self);
        }
        self.ends.get_or_insert_with(|| {
            Box::new(Ends {
                waiting: BTreeMap::new(),
                count: 0,
                was_complete: false,
                stage: Stage::All,
                behind: BTreeMap::new(),
                last: vec![],
                end,
                end_circle,
                made,
                finish,
            })
        })
    }
}

/// From here on, an object has something to do before it goes away.
pub fn begins(cx: &mut Context, object: Ref) {
    objects::note_del(cx, object);
    let ends = cx.ends();
    let waiting = Waiting { object, number: ends.count, is_complete: false, is_told: false };
    ends.count += 1;
    ends.waiting.insert(object.address(), waiting);
}

pub fn completes(cx: &mut Context, object: Ref) {
    if let Some(waiting) = cx.ends().waiting.get_mut(&object.address()) {
        waiting.is_complete = true;
    }
}

pub fn was_complete(cx: &mut Context) -> bool {
    cx.ends().was_complete
}

/// The object that a weak reference leads to, with one more owner.
pub fn weak_object(_: &mut Context, address: i64) -> Ref {
    objects::at_address(address).keep()
}

pub fn weak_stage(cx: &mut Context) -> i64 {
    cx.ends().stage as i64
}

/// Leaves an object to the exception that is on its way out of the function.
pub fn leave_behind(cx: &mut Context, object: Ref) {
    if !object.is_none() {
        let error = errors::pending(cx).address();
        cx.ends().behind.entry(error).or_default().push(object.keep());
    }
}

/// Hands over what a variable of a module has when the program ends.
pub fn is_last(cx: &mut Context, object: Ref) {
    if !object.is_none() {
        cx.ends().last.push(object.keep());
    }
}

/// Notes an object that Python makes without its `__init__`.
fn made(cx: &mut Context, new: Ref) {
    if cx.shapes()[new.shape_number()].has_del() {
        begins(cx, new);
        completes(cx, new);
    }
}

/// Calls the `__del__` of an object that hasn't ended. A weak reference can still lead to it then.
fn tell(cx: &mut Context, object: Ref) {
    let ends = cx.ends();
    let Some(waiting) = ends.waiting.remove(&object.address()) else { return };
    if !waiting.is_told {
        ends.was_complete = waiting.is_complete;
        objects::hold_for(cx, &[object], |cx| hooks::end(cx, object, Hook::Del));
    }
    if hooks::can_be_weak(cx, object) {
        cx.ends().waiting.insert(object.address(), Waiting { is_told: true, ..waiting });
    }
}

/// Ends weak references to objects.
fn end_weak(cx: &mut Context, all: &[Ref], stage: Stage) {
    objects::hold_for(cx, all, |cx| {
        for (place, &object) in all.iter().enumerate() {
            let is_last = place + 1 == all.len();
            cx.ends().stage = if let (Stage::Told, true) = (stage, is_last) { Stage::LastTold } else { stage };
            hooks::end(cx, object, Hook::Weak);
        }
        cx.ends().stage = Stage::All;
    });
}

fn end(cx: &mut Context, object: Ref) -> Option<Vec<Ref>> {
    tell(cx, object);
    (object.owners() == 0).then(|| {
        if cx.ends().waiting.remove(&object.address()).is_some() {
            end_weak(cx, &[object], Stage::All);
        }
        let mut all = objects::inside(cx, object);
        // An exception gives up its traceback first.
        let behind = cx.ends().behind.remove(&object.address()).unwrap_or_default();
        all.splice(0..0, behind);
        all
    })
}

fn end_circle(cx: &mut Context, dead: &[Ref]) -> bool {
    let waiting = &cx.ends().waiting;
    let is_waiting = |object: &Ref| {
        let waiting = waiting.get(&object.address())?;
        Some((waiting.number, *object, waiting.is_told))
    };
    let mut ending: Vec<(u64, Ref, bool)> = dead.iter().filter_map(is_waiting).collect();
    ending.sort_unstable_by_key(|(number, ..)| *number);
    let weak: Vec<Ref> = ending.iter().map(|end| end.1).filter(|&object| hooks::can_be_weak(cx, object)).collect();
    if ending.iter().all(|&(_, _, is_told)| is_told) {
        weak.iter().for_each(|object| _ = cx.ends().waiting.remove(&object.address()));
        end_weak(cx, &weak, Stage::Rest);
        return false;
    }
    // What they do can change who owns whom, so they are looked at again afterwards.
    objects::note_again(cx, dead);
    ending.iter().for_each(|(_, object, _)| _ = object.keep());
    end_weak(cx, &weak, Stage::Told);
    ending.iter().for_each(|&(_, object, _)| tell(cx, object));
    ending.into_iter().for_each(|(_, object, _)| objects::drop(cx, object));
    true
}

/// `exits` says whether the program ended with `sys.exit`, which Python forgets first.
fn finish(cx: &mut Context, exits: bool) {
    let count = cx.ends().count;
    if !exits {
        objects::find_circles(cx);
    }
    errors::drop_pending(cx);
    let behind = core::mem::take(&mut cx.ends().behind);
    behind.into_values().flatten().for_each(|object| objects::drop(cx, object));
    objects::find_circles(cx);
    hooks::tell_last(cx);
    for object in reached(cx) {
        tell(cx, object);
    }
    // The rest is where Python wouldn't find it either, such as in a cycle that was left alone.
    let mut rest: Vec<(u64, Ref)> = cx.ends().waiting.values().map(|w| (w.number, w.object)).collect();
    rest.retain(|(number, _)| *number < count);
    rest.sort_unstable_by_key(|(number, _)| *number);
    rest.into_iter().for_each(|(_, object)| tell(cx, object));
}

fn is_of_library(cx: &mut Context, object: Ref) -> bool {
    let layout = &cx.shapes()[object.shape_number()].layout;
    matches!(layout, Layout::Class { name, .. } if matches!(name.as_str(), "deque" | "OrderedDict"))
}

/// Everything that the variables of the modules lead to, one level after the other.
fn reached(cx: &mut Context) -> Vec<Ref> {
    let last = core::mem::take(&mut cx.ends().last);
    let mut open: VecDeque<(Ref, u32)> = last.into_iter().map(|object| (object, 0)).collect();
    let (mut seen, mut found) = (BTreeSet::new(), vec![]);
    while let Some((object, level)) = open.pop_front() {
        if level > 0 {
            // Python comes to the tuple around it first.
            open.push_back((object, level - 1));
            continue;
        }
        if !seen.insert(object.address()) {
            continue;
        }
        let inside = objects::inside_by_level(cx, object);
        if is_of_library(cx, object) {
            // Python has nothing between it and its items.
            for (list, _) in inside {
                open.extend(objects::inside_by_level(cx, list).into_iter().rev());
            }
        } else {
            open.extend(inside);
            found.push(object);
        }
    }
    found
}
