//! Asks objects questions: how to show them, whether they are equal, their hash, and which one
//! comes first.
//!
//! The objects can be anywhere inside of a list or another value. The answers are methods of the
//! program, so compiled code calls the runtime, which calls compiled code again.

use crate::contents::{Wanted, compare};
use crate::large::{self, Alone};
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::values::{Fields, Place, Value};
use crate::word::Word;
use crate::{Context, maps, objects, word};
use alloc::{boxed::Box, vec, vec::Vec};
use core::arch::naked_asm;
use core::cmp::Ordering;
use typhon_abi::layout::Equality;
use typhon_abi::{Failure, Hook, Layout, Shape};

/// For each shape, the functions that answer.
pub type Hooks = Vec<[Option<Answerer>; Hook::ALL.len()]>;

/// A function that answers a question.
#[derive(Clone, Copy)]
pub struct Answerer {
    pub address: usize,
    /// Finds its wide version, which has to answer while objects have large numbers. `None` if that
    /// makes no difference, or if the function tests that itself.
    pub find_wide: Option<fn(&mut Context, usize) -> usize>,
}

/// Asks the class of a shape about one or two objects, if it has a method for that.
fn ask(cx: &mut Context, (shape, hook): (usize, Hook), asked: [Option<Asked>; 2]) -> Option<i64> {
    let answerer = cx.hook(shape, hook)?;
    let new = asked.map(|asked| asked.filter(|asked| asked.needs_header(cx)).map(|asked| asked.fields.copied(cx)));
    let own = |index: usize| asked[index].map_or(0, |asked| asked.fields.address());
    let addresses = [0, 1].map(|index| new[index].map_or(own(index), Ref::address));
    let answer = match answerer.find_wide {
        Some(find_wide) if cx.large != 0 => {
            let wide = find_wide(cx, answerer.address);
            cx.take(addresses);
            // SAFETY: the wide version answers the same question, and `take` stored its arguments.
            // The first argument here is the point where it starts, which is 0.
            unsafe { call(cx, 0, 0, wide) }
        }
        // SAFETY: the program registered this function for this question about such objects.
        _ => unsafe { call(cx, addresses[0], addresses[1], answerer.address) },
    };
    new.into_iter().flatten().for_each(|object| objects::drop(cx, object));
    Some(answer)
}

/// The same for questions whose answer is an object. The caller owns it.
fn ask_for_object(cx: &mut Context, hook: Hook, asked: Asked) -> Option<Ref> {
    let is_object = matches!(hook, Hook::Show | Hook::Tell | Hook::Plain | Hook::Real);
    assert!(is_object, "the others are answered with numbers");
    // SAFETY: the answers to these questions are objects.
    ask(cx, (asked.shape(), hook), [Some(asked), None]).map(|answer| unsafe { Ref::at(answer as usize) })
}

/// Calls compiled code, which expects the context in a register of its own.
///
/// # Safety
/// `function` must be the address of an answer to this kind of question.
#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn call(context: *mut Context, object: usize, other: usize, function: usize) -> i64 {
    naked_asm!(
        "stp x29, x30, [sp, #-32]!",
        "str x21, [sp, #16]",
        "mov x29, sp",
        "mov x21, x0",
        "mov x0, x1",
        "mov x1, x2",
        "blr x3",
        "ldr x21, [sp, #16]",
        "ldp x29, x30, [sp], #32",
        "ret",
    )
}

/// Calls compiled code, which expects the context in a register of its own.
///
/// # Safety
/// `function` must be the address of an answer to this kind of question.
#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "sysv64" fn call(context: *mut Context, object: usize, other: usize, function: usize) -> i64 {
    naked_asm!(
        "push rbp",
        "mov rbp, rsp",
        "push r15",
        "sub rsp, 8",
        "mov r15, rdi",
        "mov rdi, rsi",
        "mov rsi, rdx",
        "call rcx",
        "add rsp, 8",
        "pop r15",
        "pop rbp",
        "ret",
    )
}

/// An object with a class, which can also be a value inside of something else.
#[derive(Clone, Copy)]
struct Asked<'p> {
    fields: Fields<'p>,
    /// The class that is above all objects that a method for it knows.
    root: Shape,
    /// Whether it has no identity, so two equal ones can't be told apart.
    is_value: bool,
    /// Whether it has no header.
    is_part: bool,
}

impl Asked<'_> {
    /// Whether it needs a header, because only that says that its ints are large.
    fn needs_header(&self, cx: &mut Context) -> bool {
        self.is_part && cx.large != 0 && self.fields.looks_large(cx)
    }

    fn shape(&self) -> usize {
        self.fields.shape_number()
    }

    /// Whether both are the same object.
    fn is(&self, other: &Asked) -> bool {
        !self.is_value && self.fields.address() == other.fields.address()
    }
}

/// The object at a place, if there is one with a class.
fn object_at<'p>(cx: &mut Context, place: Place<'p>) -> Option<Asked<'p>> {
    let (fields, is_part) = match place.value(cx)? {
        Value::Object(object) => (Fields::of(cx, object)?, false),
        Value::Fields(fields) => (fields, true),
        _ => return None,
    };
    let Layout::Class { equality, root, .. } = cx.shapes()[fields.shape_number()].layout else { return None };
    Some(Asked { fields, root, is_value: equality == Equality::Copies, is_part })
}

impl Context {
    /// Registers the function that answers a question about objects of a shape.
    pub(crate) fn add_hook(&mut self, shape: usize, hook: Hook, function: Answerer) {
        let count = self.shapes().len();
        self.hooks.get_or_insert_with(|| Box::new(vec![[None; Hook::ALL.len()]; count]))[shape][hook as usize] =
            Some(function);
        match hook {
            Hook::Hash => objects::note_hash(self, shape),
            Hook::End => objects::note_end(self, shape),
            _ => {}
        }
    }

    #[inline(always)]
    pub(crate) fn has_hooks(&self) -> bool {
        self.hooks.is_some()
    }

    fn hook(&self, shape: usize, hook: Hook) -> Option<Answerer> {
        self.hooks.as_ref()?[shape][hook as usize]
    }
}

/// Whether a class has a say in the hash of its objects, or in what they are equal to.
pub fn decides_about_keys(cx: &mut Context, shape: usize) -> bool {
    let hooks = [Hook::Hash, Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others];
    hooks.into_iter().any(|hook| cx.hook(shape, hook).is_some())
}

/// The text that an object's own method shows for it. The caller owns the text. It is empty if the
/// method raises an exception, or if another exception was pending.
pub fn show(cx: &mut Context, place: Place) -> Option<Text> {
    let found = object_at(cx, place)?;
    cx.hook(found.shape(), Hook::Show)?;
    if cx.failure().is_some() {
        return Some(Text::of(text::empty()));
    }
    // An unfinished text waits until the method has returned.
    let kept = cx.set_aside();
    let text = ask_for_object(cx, Hook::Show, found)?;
    cx.take_up(kept);
    Some(Text::of(if cx.failure().is_some() { text::empty() } else { text }))
}

/// The message of an exception, if its class has its own `__str__`. That can fail.
pub fn tell(cx: &mut Context, error: Ref) -> Option<Text> {
    let found = object_at(cx, Place::object(&error))?;
    ask_for_object(cx, Hook::Tell, found).map(Text::of)
}

/// Whether the class of an object defines its hash.
pub fn has_hash(cx: &mut Context, place: Place) -> bool {
    object_at(cx, place).is_some_and(|found| cx.hook(found.shape(), Hook::Hash).is_some())
}

/// The hash of an object, if its class defines one.
pub fn hash(cx: &mut Context, place: Place) -> Option<Result<i64, Failure>> {
    let found = object_at(cx, place)?;
    let hash = ask(cx, (found.shape(), Hook::Hash), [Some(found), None])?;
    if let Some(failure) = cx.failure() {
        return Some(Err(failure));
    }
    let whole = word::answer(cx, hash);
    let hash = maps::hash_given_word(cx, whole);
    word::drop(cx, whole);
    Some(Ok(hash))
}

/// Tells an object that it goes away.
pub fn end(cx: &mut Context, object: Ref, hook: Hook) {
    let Some(found) = object_at(cx, Place::object(&object)) else { return };
    // An exception can be on its way, and a text can be unfinished.
    let (failed, kept) = (cx.set_failure_aside(), cx.set_aside());
    ask(cx, (found.shape(), hook), [Some(found), None]);
    cx.take_up(kept);
    cx.take_up_failure(failed);
}

/// Whether weak references can lead to an object.
pub fn can_be_weak(cx: &Context, object: Ref) -> bool {
    cx.hook(object.shape_number(), Hook::Weak).is_some()
}

/// Asks for what the variables of the modules have, once the program ends.
pub fn tell_last(cx: &mut Context) {
    ask(cx, (0, Hook::Last), [None, None]);
}

/// Lets the program look at the signals that have come. Returns `false` if it has nothing for them.
pub fn tell_signal(cx: &mut Context) -> bool {
    ask(cx, (0, Hook::Signal), [None, None]).is_some()
}

/// The plain value that a member of an enum or a named tuple stands for.
pub enum Plain {
    /// The number, also in the form that a place needs.
    Number(Word, Alone),
    Real(f64),
    Object(Ref),
}

impl Plain {
    pub fn place(&self) -> Place<'_> {
        match self {
            Plain::Number(_, number) => Place::whole(number),
            Plain::Real(number) => Place::real(number),
            Plain::Object(object) => Place::object(object),
        }
    }

    pub fn drop(self, cx: &mut Context) {
        match self {
            Plain::Number(number, _) => word::drop(cx, number),
            Plain::Real(_) => {}
            Plain::Object(object) => objects::drop(cx, object),
        }
    }
}

/// The number, the text or the tuple that an object stands for, if there is one. That never fails.
pub fn plain(cx: &mut Context, place: Place) -> Option<Plain> {
    let found = object_at(cx, place)?;
    if let Some(number) = ask(cx, (found.shape(), Hook::Number), [Some(found), None]) {
        let whole = word::answer(cx, number);
        return Some(Plain::Number(whole, large::alone(whole)));
    }
    if cx.hook(found.shape(), Hook::Real).is_some() {
        let kept = cx.set_aside();
        let text = Text::of(ask_for_object(cx, Hook::Real, found)?);
        cx.take_up(kept);
        let number = text.str().parse().expect("`repr` writes numbers like this");
        objects::drop(cx, text.object());
        return Some(Plain::Real(number));
    }
    let answer = ask_for_object(cx, Hook::Plain, found)?;
    if object_at(cx, Place::object(&answer)).is_none_or(|answer| answer.shape() != found.shape()) {
        return Some(Plain::Object(answer));
    }
    // An object of a class below `float` answers with itself, because it starts with the number.
    let first = Fields::of(cx, answer).and_then(|fields| fields.first(cx));
    let number = match first.and_then(|first| first.value(cx)) {
        Some(Value::Float(number)) => Plain::Real(number),
        _ => unreachable!("nothing else gives itself"),
    };
    objects::drop(cx, answer);
    Some(number)
}

/// Whether an object can be equal to something that isn't an object, if its class has a say in that.
fn can_equal_others(cx: &mut Context, place: Place) -> Option<bool> {
    let found = object_at(cx, place)?;
    ask(cx, (found.shape(), Hook::Others), [Some(found), None]).map(|answer| answer & 1 != 0)
}

/// Compares two values of which at least one stands for a number, a text or a tuple. Two objects of
/// the same class don't need that.
#[cold]
pub fn compared_plain(cx: &mut Context, a: Place, b: Place, what: Wanted) -> Option<Result<Option<Ordering>, Failure>> {
    let shapes = [a, b].map(|place| object_at(cx, place).map(|found| found.shape()));
    if shapes[0] == shapes[1] {
        return None;
    }
    // If one of them is what the other one has inside, their class says whether they are equal.
    let is_like = |cx: &mut Context, plain: &Option<Plain>, shape| {
        plain.as_ref().is_some_and(|plain| shape == object_at(cx, plain.place()).map(|found| found.shape()))
    };
    let mut x = plain(cx, a);
    let y = if is_like(cx, &x, shapes[1]) { None } else { plain(cx, b) };
    if y.is_some() && is_like(cx, &y, shapes[0]) {
        x.take().into_iter().for_each(|plain| plain.drop(cx));
    }
    if x.is_none() && y.is_none() {
        return None;
    }
    // An `__eq__` that takes more than what its object stands for would have to say it.
    let mut asks = [a, b].map(|place| if what == Wanted::Equality { can_equal_others(cx, place) } else { None });
    if x.is_none() {
        asks[0] = None;
    }
    if y.is_none() {
        asks[1] = None;
    }
    if asks.iter().any(Option::is_some) {
        [x, y].into_iter().flatten().for_each(|plain| plain.drop(cx));
        // Below the same class, one of their methods takes the other object.
        let [first, second] = shapes.map(|shape| Some(cx.hook(shape?, Hook::Equal)?.address));
        if first.is_some() && first == second {
            return None;
        }
        let is_open = asks.contains(&Some(true)) && [a, b].iter().all(|place| place.sure(cx).is_some());
        return Some(match is_open {
            true => Err(Failure::OtherEqual),
            false => Ok(None),
        });
    }
    let order = compare(cx, x.as_ref().map_or(a, Plain::place), y.as_ref().map_or(b, Plain::place), what);
    [x, y].into_iter().flatten().for_each(|plain| plain.drop(cx));
    Some(order)
}

/// The answer about two values. `Nobody` means that no class has a method for the question.
pub enum Answer {
    Nobody,
    Is(Option<Ordering>),
    /// It depends on whether they are the same object, which is unknown.
    Unclear,
    Fails(Failure),
}

/// Compares two values if one of their classes defines how. With `by_identity`, an object is always
/// equal to itself.
#[cold]
pub fn compared(cx: &mut Context, a: Place, b: Place, by_identity: bool, what: Wanted, inside: bool) -> Answer {
    let (x, y) = (object_at(cx, a), object_at(cx, b));
    let Some(first) = x.or(y) else { return Answer::Nobody };
    if what != Wanted::Equality {
        let (Some(_), Some(x), Some(y)) = (cx.hook(first.shape(), Hook::Before), x, y) else {
            return Answer::Nobody;
        };
        if x.is(&y) {
            return Answer::Is(Some(Ordering::Equal));
        }
        if inside {
            // The first parts that aren't equal decide.
            match compare(cx, a, b, Wanted::Equality) {
                Ok(Some(Ordering::Equal)) => return Answer::Is(Some(Ordering::Equal)),
                Ok(_) => {}
                Err(failure) => return Answer::Fails(failure),
            }
        }
        let is_less = what == Wanted::Less;
        let (left, right) = if is_less { (x, y) } else { (y, x) };
        let answer = ask(cx, (first.shape(), Hook::Before), [Some(left), Some(right)]);
        let holds = answer.is_some_and(|answer| answer & 1 != 0);
        if let Some(failure) = cx.failure() {
            return Answer::Fails(failure);
        }
        return Answer::Is(Some(if holds == is_less { Ordering::Less } else { Ordering::Greater }));
    }
    // If only some classes have a method for that, it can be that of the second value.
    let shapes = [x, y].map(|object| object.map(|object| object.shape()));
    let shapes = shapes.map(|shape| shape.filter(|&shape| cx.hook(shape, Hook::Equal).is_some()));
    let Some(shape) = shapes[0].or(shapes[1]) else { return Answer::Nobody };
    if let (Some(x), Some(y), true) = (x, y, by_identity)
        && x.is(&y)
    {
        return Answer::Is(Some(Ordering::Equal));
    }
    // A method knows all objects that have the same root, and none of the others.
    let other = y.filter(|y| x.is_some_and(|x| x.root == y.root));
    let asked = match other {
        Some(_) => [Some((shape, first)), None],
        None => [shapes[0].zip(x), shapes[1].zip(y)],
    };
    for ((shape, object), stranger) in asked.into_iter().zip([b, a]).filter_map(|(asked, b)| Some((asked?, b))) {
        // The method gets `None` for something that it doesn't know, if it does the same with both.
        if other.is_none()
            && stranger.sure(cx).is_some()
            && let Some(can_be) = ask(cx, (shape, Hook::Others), [Some(object), None])
        {
            if can_be & 1 != 0 {
                return Answer::Fails(Failure::OtherEqual);
            }
            continue;
        }
        let is_equal = ask(cx, (shape, Hook::Equal), [Some(object), other]);
        if let Some(failure) = cx.failure() {
            return Answer::Fails(failure);
        }
        if is_equal.is_some_and(|answer| answer & 1 != 0) {
            return Answer::Is(Some(Ordering::Equal));
        }
    }
    if let (true, true, Some(other)) = (by_identity, first.is_value, other)
        && first.fields.is_same(cx, other.fields)
    {
        return Answer::Unclear;
    }
    Answer::Is(None)
}
