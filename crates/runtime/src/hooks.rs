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
use typhon_abi::{Failure, Hook, Layout, Shape, foreign, kind};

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
    Hook::KEYS.into_iter().any(|hook| cx.hook(shape, hook).is_some())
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

/// The kinds of values that an object can be equal to, if its class has a say in that.
fn kinds_of(cx: &mut Context, object: &Asked) -> Option<u8> {
    ask(cx, (object.shape(), Hook::Others), [Some(*object), None]).map(|kinds| kinds as u8)
}

/// What a value without a class is for an object. `None` is of no kind.
fn kind_at(cx: &mut Context, place: Place) -> u8 {
    match place.value(cx) {
        None => 0,
        Some(Value::Bool(_)) => kind::BOOL,
        Some(Value::Int(_)) => kind::INT,
        Some(Value::Float(_)) => kind::FLOAT,
        Some(Value::Text(_)) => kind::TEXT,
        Some(Value::Object(_) | Value::Fields(_)) => kind::GROUP,
    }
}

/// Asks an object about one that has nothing to do with it. The answer is one of [`foreign`].
fn ask_foreign(cx: &mut Context, object: &Asked, other: &Asked) -> Result<u8, Failure> {
    if cx.hook(object.shape(), Hook::Foreign).is_none() {
        return Ok(foreign::UNKNOWN);
    }
    // Only the header of the other one says what it is.
    let new = other.is_part.then(|| other.fields.copied(cx));
    let fields = new.and_then(|new| Fields::of(cx, new)).unwrap_or(other.fields);
    let other = Asked { fields, is_part: false, ..*other };
    let answer = ask(cx, (object.shape(), Hook::Foreign), [Some(*object), Some(other)]);
    new.into_iter().for_each(|new| objects::drop(cx, new));
    cx.failure().map_or(Ok(answer.map_or(foreign::UNKNOWN, |answer| answer as u8)), Err)
}

/// The same for anything that has nothing to do with it. The answer is never that this is unknown.
fn ask_about(cx: &mut Context, object: &Asked, (other, place): &(Option<Asked>, Place)) -> Result<u8, Failure> {
    let kind = match other {
        None => kind_at(cx, *place),
        Some(other) => match ask_foreign(cx, object, other)? {
            foreign::UNKNOWN => kind::OBJECT,
            answer => return Ok(answer),
        },
    };
    let kinds = if kind == 0 { kind::ASKED } else { kinds_of(cx, object).unwrap_or(kind::ASKED) };
    if kinds & kind != 0 {
        return Err(Failure::OtherEqual);
    }
    // The method gets `None` for something that it doesn't know, if it does the same with both.
    if kinds & kind::ASKED != 0 {
        let answer = ask(cx, (object.shape(), Hook::Equal), [Some(*object), None]);
        if let Some(failure) = cx.failure() {
            return Err(failure);
        }
        if answer.is_some_and(|answer| answer & 1 != 0) {
            return Ok(foreign::YES);
        }
    }
    Ok(if kinds & kind::FINAL != 0 { foreign::NO } else { foreign::OPEN })
}

/// Compares two values of which at least one stands for a number, a text or a tuple. Two objects of
/// the same class don't need that.
#[cold]
pub fn compared_plain(cx: &mut Context, a: Place, b: Place, what: Wanted) -> Option<Result<Option<Ordering>, Failure>> {
    let objects = [object_at(cx, a), object_at(cx, b)];
    let shapes = [0, 1].map(|index: usize| objects[index].as_ref().map(Asked::shape));
    if shapes[0] == shapes[1] {
        return None;
    }
    // If one of them is what the other one has inside, their class says whether they are equal.
    let is_like = |cx: &mut Context, plain: &Option<Plain>, shape| {
        plain.as_ref().is_some_and(|plain| shape == object_at(cx, plain.place()).map(|found| found.shape()))
    };
    let mut x = plain(cx, a);
    let mut is_inside = is_like(cx, &x, shapes[1]);
    let y = if is_inside { None } else { plain(cx, b) };
    if y.is_some() && is_like(cx, &y, shapes[0]) {
        x.take().into_iter().for_each(|plain| plain.drop(cx));
        is_inside = true;
    }
    let has_plain = [x.is_some(), y.is_some()];
    if has_plain == [false; 2] {
        return None;
    }
    let is_alone = has_plain != [true; 2] && !is_inside;
    let said = match what {
        Wanted::Equality => said_by_methods(cx, &objects, has_plain, is_alone),
        _ => Said::Nothing,
    };
    let answer = match said {
        Said::Nothing => {
            Some(compare(cx, x.as_ref().map_or(a, Plain::place), y.as_ref().map_or(b, Plain::place), what))
        }
        Said::Later => None,
        Said::Is(is_equal) => Some(Ok(is_equal.then_some(Ordering::Equal))),
        Said::Open if [a, b].iter().any(|place| place.sure(cx).is_none()) => Some(Ok(None)),
        Said::Open => Some(Err(Failure::OtherEqual)),
        Said::Fails(failure) => Some(Err(failure)),
    };
    [x, y].into_iter().flatten().for_each(|plain| plain.drop(cx));
    answer
}

/// What the methods of two objects say, of which at least one stands for something else.
enum Said {
    /// What they stand for decides.
    Nothing,
    /// One of the methods knows both objects.
    Later,
    Is(bool),
    /// This version can't ask it about anything but `None`.
    Open,
    Fails(Failure),
}

fn said_by_methods(cx: &mut Context, objects: &[Option<Asked>; 2], has_plain: [bool; 2], is_alone: bool) -> Said {
    let equal = [0, 1].map(|index: usize| Some(cx.hook(objects[index].as_ref()?.shape(), Hook::Equal)?.address));
    let mut said = Said::Nothing;
    if let [Some(first), Some(second)] = objects {
        // The method of the one that stands for nothing can have a test for the class of the other one.
        if is_alone && first.root == second.root && equal[has_plain[0] as usize].is_some() {
            return Said::Later;
        }
        for (index, object, other) in [(0, first, second), (1, second, first)] {
            match ask_foreign(cx, object, other) {
                // Nobody asks it again about what the other one stands for.
                Ok(foreign::OPEN) if !has_plain[index] => said = Said::Is(false),
                Ok(foreign::OPEN | foreign::UNKNOWN) => {}
                Ok(answer) => return Said::Is(answer == foreign::YES),
                Err(failure) => return Said::Fails(failure),
            }
        }
    }
    // An `__eq__` that takes more than what its object stands for would have to say it.
    for (object, _) in objects.iter().zip(has_plain).filter(|one| one.1) {
        match object.as_ref().and_then(|object| kinds_of(cx, object)) {
            None => {}
            // Below the same class, one of their methods takes the other object.
            Some(_) if equal[0].is_some() && equal[0] == equal[1] => return Said::Later,
            Some(kinds) if kinds & kind::ALL != 0 => said = Said::Open,
            Some(_) if matches!(said, Said::Open) => {}
            Some(_) => said = Said::Is(false),
        }
    }
    said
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
    // A method knows all objects that have the same root, and none of the others.
    let (Some(x), Some(y)) = (x, y) else { return compared_strangers(cx, [(x, a), (y, b)]) };
    if x.root != y.root {
        return compared_strangers(cx, [(Some(x), a), (Some(y), b)]);
    }
    // If only some classes have a method for that, it can be that of the second value.
    let shapes = [x.shape(), y.shape()];
    let Some(shape) = shapes.into_iter().find(|&shape| cx.hook(shape, Hook::Equal).is_some()) else {
        return Answer::Nobody;
    };
    if by_identity && x.is(&y) {
        return Answer::Is(Some(Ordering::Equal));
    }
    let is_equal = ask(cx, (shape, Hook::Equal), [Some(x), Some(y)]).is_some_and(|answer| answer & 1 != 0);
    if let Some(failure) = cx.failure() {
        return Answer::Fails(failure);
    }
    if is_equal {
        return Answer::Is(Some(Ordering::Equal));
    }
    if by_identity && x.is_value && x.fields.is_same(cx, y.fields) {
        return Answer::Unclear;
    }
    Answer::Is(None)
}

/// Whether two values are equal that have nothing to do with each other. The first one is asked
/// first.
fn compared_strangers(cx: &mut Context, both: [(Option<Asked>, Place); 2]) -> Answer {
    let mut is_asked = false;
    for (object, other) in [(&both[0], &both[1]), (&both[1], &both[0])] {
        let Some(object) = &object.0 else { continue };
        if cx.hook(object.shape(), Hook::Equal).is_none() {
            continue;
        }
        is_asked = true;
        match ask_about(cx, object, other) {
            Ok(foreign::YES) => return Answer::Is(Some(Ordering::Equal)),
            Ok(foreign::NO) => break,
            Ok(_) => {}
            Err(failure) => return Answer::Fails(failure),
        }
    }
    if is_asked { Answer::Is(None) } else { Answer::Nobody }
}
