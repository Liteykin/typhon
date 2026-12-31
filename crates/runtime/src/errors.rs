//! Exceptions: how they are raised and caught, and what an uncaught one reports.
//!
//! While an exception is pending, the context has a failure. At first this is only a number, which
//! is enough if the program stops anyway. It becomes an object at the first place where a handler
//! could need one. The exception notes that place, and then a place in every function that it
//! leaves, so the stack doesn't have to be searched for it.

use crate::lists::{self, List, Texts};
use crate::objects::{self, Header, Ref};
use crate::os;
use crate::text::{self, Text};
use crate::values::{Place, Value};
use crate::{Context, hooks, pretty, traceback};
use alloc::{boxed::Box, format, string::String, vec, vec::Vec};
use core::cell::Cell;
use core::ffi::c_long;
use core::mem::offset_of;
use typhon_abi::layout::{EXIT, exception, exceptions_of};
use typhon_abi::near::{ONLY_SHOWN, closest, instead};
use typhon_abi::{Failure, Layout, Type};

/// An exception that is an object. Compiled code only passes objects of exception classes for it.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Exception(Ref);

/// The shape of an exception. Compiled code only passes shapes of exception classes for it.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Kind(usize);

/// The start of every exception in memory, which matches `builtins.py`.
#[repr(C)]
struct Start {
    header: Header,
    text: Cell<Text>,
    args: Cell<Text>,
    /// Another exception or `None`, like `context`.
    cause: Cell<Ref>,
    context: Cell<Ref>,
    is_quiet: Cell<bool>,
    /// Where it was raised, or 0. Most exceptions are handled in the same function and need no
    /// list.
    place: Cell<usize>,
    /// The places that it passed through after the first one, if there are any.
    trace: Cell<Ref>,
}

const _: () = {
    assert!(offset_of!(Start, header) == 0);
    assert!(offset_of!(Start, text) == exception::TEXT as usize);
    assert!(offset_of!(Start, args) == exception::ARGS as usize);
    assert!(offset_of!(Start, cause) == exception::CAUSE as usize);
    assert!(offset_of!(Start, context) == exception::CONTEXT as usize);
    assert!(offset_of!(Start, is_quiet) == exception::IS_QUIET as usize);
    assert!(offset_of!(Start, place) == exception::PLACE as usize);
    assert!(offset_of!(Start, trace) == exception::TRACE as usize);
    assert!(size_of::<Start>() == 8 + 8 * exception::COUNT);
};

/// Data that only programs need that raise or catch exceptions.
pub struct Errors {
    /// The pending exception, once it is an object.
    raised: Option<Exception>,
    /// The exceptions that are being handled, with the innermost one at the end.
    handled: Vec<Exception>,
    /// The shape of the exception for each failure that has occurred, or 0.
    shapes: [u16; Failure::ALL.len()],
    /// What only a traceback adds to the messages of a few exceptions, by their addresses. The
    /// message says whether it still is the same one.
    near: Vec<(usize, Box<str>, Box<str>)>,
    /// Reports the last exception. Calling it through this pointer keeps it out of programs that
    /// don't need it.
    pub tell: Option<fn(&mut Context, bool) -> Vec<Told>>,
}

/// An exception in a traceback.
#[derive(Clone, Debug)]
pub struct Told {
    pub kind: String,
    pub message: String,
    /// More lines for below the message.
    pub notes: String,
    /// The places that it passed through, from the inside out.
    pub places: Vec<usize>,
    /// Whether it is the cause of the next one. Otherwise, the next one was raised while it was
    /// handled.
    pub is_cause: bool,
    /// The exit status if this is a `SystemExit`. The message is printed before, if there is one.
    pub status: Option<i32>,
    /// What an `ExceptionGroup` contains, each with what led to it.
    pub inner: Vec<Vec<Told>>,
}

impl Context {
    fn errors(&mut self) -> &mut Errors {
        self.errors.get_or_insert_with(|| {
            let shapes = [0; Failure::ALL.len()];
            Box::new(Errors { raised: None, handled: vec![], shapes, near: vec![], tell: Some(tell) })
        })
    }

    /// The exception that is being handled, if there is one.
    fn handled(&mut self) -> Option<Exception> {
        self.errors().handled.last().copied()
    }

    /// The pending exception, which has to be an object.
    fn raised(&mut self) -> Exception {
        self.errors().raised.expect("an exception is pending")
    }
}

impl Exception {
    fn start<'e>(self) -> &'e Start {
        // SAFETY: every exception starts like this, and it has an owner while a routine runs.
        unsafe { &*(self.0.address() as *const Start) }
    }

    /// The exception in one of the parts of another one.
    fn in_part(part: &Cell<Ref>) -> Option<Exception> {
        let object = part.get();
        (!object.is_none()).then_some(Exception(object))
    }

    /// All places that it passed through after the first one.
    fn trace(self, cx: &mut Context) -> Option<List> {
        let list = self.start().trace.get();
        if list.is_none() { None } else { List::of(cx, list) }
    }

    /// The attributes that all exceptions of this program have after those in [`Start`].
    fn more_attributes<'s>(cx: &mut Context) -> &'s [(String, Type)] {
        let Layout::Class { fields, .. } = &cx.shapes()[exception::SHAPE].layout else {
            unreachable!("`BaseException` is a class")
        };
        fields.get(exception::COUNT..).unwrap_or_default()
    }

    /// The object that is the attribute with this index after those in [`Start`].
    fn attribute<'e>(self, index: usize) -> &'e Cell<Ref> {
        let start = self.0.address() as *const u8;
        // SAFETY: the caller got the index of an object from the layout of this exception.
        unsafe { &*start.add(size_of::<Start>() + 8 * index).cast() }
    }

    /// The list in an attribute, unless that is `None`.
    fn list(self, cx: &mut Context, index: usize) -> Option<List> {
        let list = self.attribute(index).get();
        if list.is_none() { None } else { List::of(cx, list) }
    }

    /// What a group contains, which is in the attribute with this number.
    fn inner(self, cx: &mut Context, place: usize) -> Vec<Exception> {
        // SAFETY: the layout of the group says that this attribute comes here, and it is set.
        let all = unsafe { *(self.0.address() as *const Ref).add(1 + place) };
        List::of(cx, all).map_or(vec![], |all| all.objects(cx).iter().map(|&error| Exception(error)).collect())
    }

    /// Where the notes of all exceptions are, if the program ever makes some.
    fn place_of_notes(cx: &mut Context) -> Option<usize> {
        Exception::more_attributes(cx).iter().position(|(name, _)| name == "_notes")
    }
}

/// The object of an exception, or `None`.
fn object(error: Option<Exception>) -> Ref {
    error.map_or(Ref::NONE, |error| error.0)
}

/// Creates an exception. It takes over the two texts.
fn new(cx: &mut Context, kind: Kind, text: Text, args: Text) -> Exception {
    let error = Exception(objects::new_empty(cx, kind.0));
    error.start().text.set(text);
    error.start().args.set(args);
    error
}

pub fn new_error(cx: &mut Context, kind: Kind, text: Text, args: Text) -> Ref {
    text.object().keep();
    args.object().keep();
    new(cx, kind, text, args).0
}

/// The shape of a built-in exception. A program can have another class with that name, but that one
/// comes later.
fn kind_of(cx: &mut Context, failure: Failure) -> Kind {
    let known = cx.errors().shapes[failure as usize];
    if known != 0 {
        return Kind(known.into());
    }
    let wanted = failure.exception().expect("it can be caught");
    let is_it = |layout: &Layout| matches!(layout, Layout::Class { name, .. } if short(name) == wanted);
    let shape = cx.shapes().iter().position(|shape| is_it(&shape.layout));
    let shape = shape.expect("the program contains Python's exceptions");
    cx.errors().shapes[failure as usize] = shape as u16;
    Kind(shape)
}

/// The object for a failure of the runtime.
fn object_for(cx: &mut Context, failure: Failure) -> Exception {
    let given = cx.take_message();
    let message = given.as_deref().unwrap_or(failure.message());
    let (message, near) = message.split_once(ONLY_SHOWN).unwrap_or((message, ""));
    let kind = kind_of(cx, failure);
    let text = text::new(cx, &[message]);
    let args = match failure {
        // The message is the `repr` of the key.
        _ if failure.exception() == Some("KeyError") => text.keep(),
        Failure::NotUtf8 => cx.arguments.take().map_or(Ref::NONE, |args| text::new(cx, &[&args])),
        Failure::PowerTooLarge => text::new(cx, &[message.trim_matches(['(', ')'])]),
        _ if message.is_empty() && given.is_none() => text::empty(),
        // Python keeps the number and its meaning in `args`, and the path in another attribute.
        _ if failure.is_about_files()
            && let Some(number) = os::number_in(message) =>
        {
            // A number of Windows is in there as well, unless there is a path.
            let is_whole = number < 0 && message == os::describe(number);
            let more = if is_whole { format!(", None, {}, None", -number) } else { String::new() };
            text::new(cx, &[&format!("{}, '{}'{more}", os::meaning(number), os::explain(number))])
        }
        _ => Ref::NONE,
    };
    let error = new(cx, kind, Text::of(text), Text::of(args));
    if !near.is_empty() {
        adds_when_shown(cx, error, near);
    }
    error
}

/// So many exceptions keep what a traceback adds to their messages.
const MOST_NEAR: usize = 16;

/// Notes what a traceback adds to the message of an exception, for the last few of them.
fn adds_when_shown(cx: &mut Context, error: Exception, near: &str) {
    let (address, message) = (error.0.address(), error.start().text.get());
    let known = &mut cx.errors().near;
    known.retain(|known| known.0 != address);
    if known.len() == MOST_NEAR {
        known.remove(0);
    }
    known.push((address, message.str().into(), near.into()));
}

/// Notes what may have been meant with the name of an attribute that isn't there.
pub fn look_for_near(cx: &mut Context, error: Exception, name: Text, names: Text) {
    let (name, names) = (name.str(), names.str().split(' '));
    if let Some(near) = closest(name, names.filter(|near| name.starts_with('_') || !near.starts_with('_'))) {
        adds_when_shown(cx, error, &instead(near, name));
    }
}

/// Adds a place to the pending exception. Fails if it can't be caught.
pub fn note(cx: &mut Context, place: usize) -> Result<(), Failure> {
    let failure = cx.failure().expect("an exception is pending");
    if !failure.can_be_caught() {
        return Err(failure);
    }
    // An incomplete text isn't needed any more.
    cx.drop_capture();
    if failure != Failure::Raised {
        let error = object_for(cx, failure);
        error.start().context.set(object(cx.handled()).keep());
        cx.errors().raised = Some(error);
        cx.fail::<()>(Failure::Raised);
    }
    let error = cx.raised();
    passes(cx, error, place as i64);
    Ok(())
}

/// Adds a place to an exception.
pub fn passes(cx: &mut Context, error: Exception, place: i64) {
    match error.start().place.get() {
        0 => error.start().place.set(place as usize),
        _ => add_place(cx, error, place),
    }
}

/// Adds a place after the first one.
fn add_place(cx: &mut Context, error: Exception, place: i64) {
    let trace = match error.trace(cx) {
        Some(trace) => trace,
        None => {
            let Layout::Class { fields, .. } = &cx.shapes()[error.0.shape_number()].layout else {
                unreachable!("every exception has a class")
            };
            let Type::Ref(shape) = fields[exception::COUNT - 1].1 else { unreachable!("this is a list") };
            let new = lists::with_room(cx, shape.0 as usize, 0).expect("it needs no room");
            error.start().trace.set(new.object());
            new
        }
    };
    lists::push_int(cx, trace, place);
}

/// Marks a place in a trace as a `yield` where an exception came out of a block. No address in a
/// program has this bit.
const ENTERED: i64 = i64::MIN;
/// The first of the bits that say which call at a place is meant. Addresses don't have them either.
const WHICH: u32 = 56;

pub fn entered(cx: &mut Context) {
    let trace = cx.raised().trace(cx);
    if let Some(last) = trace.and_then(|trace| trace.numbers_mut(cx).last_mut()) {
        *last |= ENTERED;
    }
}

pub fn left(cx: &mut Context) -> bool {
    let Some(trace) = cx.raised().trace(cx) else { return false };
    let Some(before) = trace.ints(cx).iter().rposition(|place| place & ENTERED != 0) else { return false };
    trace.cut(cx, before);
    true
}

pub fn fail(cx: &mut Context, failure: usize, message: Text, place: usize) -> Result<(), Failure> {
    if cx.failure().is_none() {
        cx.fail::<()>(Failure::ALL[failure]);
        if !message.object().is_none() {
            cx.set_message(message.str());
        }
    }
    note(cx, place)
}

/// Raises an exception, and takes it over.
pub fn throw(cx: &mut Context, error: Exception, place: usize) -> Result<(), Failure> {
    if let Some(handled) = cx.handled().filter(|&handled| handled != error) {
        break_chain(cx, handled, error);
        let old = error.start().context.replace(handled.0.keep());
        objects::drop(cx, old);
    }
    raise(cx, error);
    note(cx, place)
}

/// Takes an exception out of the contexts that lead to `last`, so that they don't lead back to it
/// once `last` is its context. A program can have made a circle of others, which the second and
/// slower look at them finds.
fn break_chain(cx: &mut Context, last: Exception, error: Exception) {
    let (mut at, mut slow, mut is_slow_next) = (last, last, false);
    while let Some(next) = Exception::in_part(&at.start().context) {
        if next == error {
            at.start().context.set(Ref::NONE);
            return objects::drop(cx, error.0);
        }
        at = next;
        if at == slow {
            return;
        }
        if is_slow_next {
            slow = Exception::in_part(&slow.start().context).expect("the other look was there before");
        }
        is_slow_next = !is_slow_next;
    }
}

/// What is wrong with a key without a hash: Python says so in a new `TypeError`, which has the
/// text of the one that came from there. Other exceptions stay what they are.
#[cold]
pub fn no_key(cx: &mut Context, failure: Failure, as_key: Failure, key: Place) -> Failure {
    if failure != Failure::Raised {
        return failure;
    }
    let error = cx.raised();
    let kind = error.0.shape_number();
    let is_it = matches!(&cx.shapes()[kind].layout, Layout::Class { name, .. } if short(name) == "TypeError");
    if !is_it || kind_of(cx, as_key).0 != kind {
        return failure;
    }
    let name = match (pretty::name_of(cx, key), key.value(cx)) {
        (Some(name), _) => String::from(name),
        (None, Some(Value::Object(object))) => name_in(cx, object.shape_number()),
        (None, Some(Value::Fields(fields))) => name_in(cx, fields.shape_number()),
        _ => unreachable!("everything else has a hash"),
    };
    // The exception itself can have a say in its text.
    cx.forget_failure();
    let said = message_of(cx, error);
    drop_pending(cx);
    let what = if as_key == Failure::NotAKey { "a dict key" } else { "a set element" };
    cx.fail_with(as_key, format!("cannot use '{name}' as {what} ({said})"));
    as_key
}

fn name_in(cx: &mut Context, shape: usize) -> String {
    match &cx.shapes()[shape].layout {
        Layout::Class { name, .. } => short(name).into(),
        _ => "tuple".into(),
    }
}

/// Makes this the pending exception.
fn raise(cx: &mut Context, error: Exception) {
    let old = cx.errors().raised.replace(error);
    objects::drop(cx, object(old));
    cx.fail(Failure::Raised)
}

/// The results of [`Failure::can_be_caught`], computed at compile time.
static CAN_BE_CAUGHT: [bool; Failure::ALL.len()] = {
    let (mut all, mut index) = ([false; Failure::ALL.len()], 0);
    while index < all.len() {
        all[index] = Failure::ALL[index].can_be_caught();
        index += 1;
    }
    all
};

pub fn forget(cx: &mut Context, _: usize) -> Result<(), Failure> {
    let failure = cx.failure().expect("an exception is pending");
    if !CAN_BE_CAUGHT[failure as usize] {
        return Err(failure);
    }
    cx.drop_capture();
    if failure != Failure::Raised {
        // There is no object yet, and none is needed.
        cx.forget_failure();
        return Ok(());
    }
    let error = catch(cx);
    objects::drop(cx, error);
    Ok(())
}

pub fn again(cx: &mut Context, error: Exception) {
    error.0.keep();
    raise(cx, error);
}

pub fn raised(cx: &mut Context) -> i64 {
    cx.raised().0.shape_number() as i64
}

pub fn catch(cx: &mut Context) -> Ref {
    cx.forget_failure();
    object(cx.errors().raised.take())
}

pub fn forget_note(cx: &mut Context) {
    cx.forget_failure();
}

pub fn handle(cx: &mut Context, error: Exception) {
    error.0.keep();
    cx.errors().handled.push(error);
}

/// Whether there is an exception that a handler has caught.
pub fn is_handling(cx: &mut Context) -> bool {
    cx.handled().is_some()
}

/// The exception that a handler has caught. There must be one.
pub fn handled_error(cx: &mut Context) -> Ref {
    cx.handled().expect("the library asked whether there is one").0.keep()
}

pub fn handled(cx: &mut Context, error: Exception) {
    let last = cx.errors().handled.pop();
    debug_assert!(last == Some(error), "handlers end in the opposite order");
    // The handler still owns it, so no cycle can become unreachable here.
    error.0.lose_one_of_more();
}

/// The exception that is on its way. It has noted the function that it leaves.
pub fn pending(cx: &mut Context) -> Ref {
    cx.raised().0
}

/// Lets go of an exception that nobody caught, once it was reported.
pub fn drop_pending(cx: &mut Context) {
    if cx.errors.is_some() {
        let error = cx.errors().raised.take();
        objects::drop(cx, object(error));
    }
}

/// Counts the objects that stop where they still have something to do before they go away.
pub fn hold(cx: &mut Context, more: i64) {
    cx.held += more;
}

pub fn held(cx: &mut Context) -> i64 {
    cx.held
}

/// Writes a line to the standard error output.
pub fn complain(_: &mut Context, text: Text) {
    os::complain(&format!("{}\n", text.str().trim_end_matches('\n')));
}

pub fn clean(cx: &mut Context, object: Ref) {
    objects::clean(cx, object);
}

/// The name of a class without the one of its file, which the names in layouts contain.
pub fn short(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(_, name)| name)
}

pub fn name_of(cx: &mut Context, object: Ref) -> Ref {
    let Layout::Class { name, .. } = &cx.shapes()[object.shape_number()].layout else {
        unreachable!("only objects of a class are asked for its name")
    };
    text::new(cx, &[short(name)])
}

/// Reports the pending exception, or the one that was being handled if the program stopped for
/// another reason. The exceptions that led to it come first.
fn tell(cx: &mut Context, is_raised: bool) -> Vec<Told> {
    let last = if is_raised { cx.errors().raised } else { cx.handled() };
    // The methods of the exceptions can fail, too. What they raise takes the place of this one.
    cx.forget_failure();
    let Some(last) = last else { return vec![] };
    last.0.keep();
    let told = about(cx, last, true);
    objects::drop(cx, last.0);
    told
}

/// The number of places in the traceback of an exception.
pub fn places(cx: &mut Context, error: Exception) -> usize {
    if error.start().place.get() == 0 { 0 } else { error.trace(cx).map_or(0, List::length) + 1 }
}

/// One of these places, without the mark for a `yield`.
pub fn place(cx: &mut Context, error: Exception, index: usize) -> i64 {
    let place = match index.checked_sub(1) {
        None => error.start().place.get() as i64,
        Some(index) => error.trace(cx).map_or(0, |trace| trace.ints(cx)[index]),
    };
    place & !ENTERED
}

/// The address that a place has, and which of the calls there is meant: any of them if this is 0,
/// or else the one with this number, from the inside out.
pub fn parts_of(place: usize) -> (usize, usize) {
    (place & ((1 << WHICH) - 1), place >> WHICH)
}

/// Leaves only the first places in the traceback of an exception.
pub fn forgets(cx: &mut Context, error: Exception, left: usize) {
    if left == 0 {
        error.start().place.set(0);
    }
    if let Some(trace) = error.trace(cx)
        && trace.length() >= left
    {
        trace.cut(cx, left.saturating_sub(1));
    }
}

/// Gives a new exception the places, the cause, the context and the notes of an old one.
pub fn follows(cx: &mut Context, new: Exception, old: Exception) {
    let (to, from) = (new.start(), old.start());
    to.place.set(from.place.get());
    if let Some(trace) = old.trace(cx) {
        let places = trace.ints(cx).to_vec();
        places.into_iter().for_each(|place| add_place(cx, new, place));
    }
    for (to, from) in [(&to.cause, &from.cause), (&to.context, &from.context)] {
        let old = to.replace(from.get().keep());
        objects::drop(cx, old);
    }
    to.is_quiet.set(true);
    if let Some(index) = Exception::place_of_notes(cx)
        && let Some(notes) = old.list(cx, index)
        && let Some(mut copy) = Texts::new(cx, notes.object().shape_number(), notes.length())
    {
        for &note in notes.texts(cx) {
            note.object().keep();
            copy.push(cx, note);
        }
        let before = new.attribute(index).replace(copy.list().object());
        objects::drop(cx, before);
    }
}

/// Whether nothing has happened to an exception since [`follows`].
pub fn is_part(cx: &mut Context, new: Exception, old: Exception) -> bool {
    let (a, b) = (new.start(), old.start());
    let mut places = |error: Exception| error.trace(cx).map_or(vec![], |trace| trace.ints(cx).to_vec());
    let is_same = (a.place.get(), a.cause.get(), a.context.get()) == (b.place.get(), b.cause.get(), b.context.get());
    is_same && places(new) == places(old)
}

/// The lines that `add_note` puts below the text of an exception.
pub fn notes(cx: &mut Context, error: Exception) -> Ref {
    let notes = notes_of(cx, error);
    text::new(cx, &[&notes])
}

fn notes_of(cx: &mut Context, error: Exception) -> String {
    let notes = Exception::place_of_notes(cx).and_then(|index| error.list(cx, index));
    notes.map_or(&[][..], |notes| notes.texts(cx)).iter().flat_map(|note| [note.str(), "\n"]).collect()
}

/// The last line of a traceback, without any notes.
pub fn line(cx: &mut Context, error: Exception) -> Ref {
    let told = about(cx, error, false).pop().expect("this is the last one");
    let between = if told.message.is_empty() { "" } else { ": " };
    text::new(cx, &[&told.kind, between, &told.message, "\n"])
}

/// Describes an exception and those that led to it. With `ends`, it ends the program.
pub fn about(cx: &mut Context, last: Exception, ends: bool) -> Vec<Told> {
    let (mut found, mut seen, mut open) = (vec![Found::new(cx, last, ends, false, 0)], vec![last], vec![0]);
    // This is the order in which Python looks at them. What led to an exception is only shown once,
    // but a group always shows what it has.
    while let Some(at) = open.pop() {
        let Found { error, ends, depth, .. } = found[at];
        let start = error.start();
        let unseen = |part| Exception::in_part(part).filter(|error| !seen.contains(error));
        let cause = unseen(&start.cause);
        let context = if start.is_quiet.get() { None } else { unseen(&start.context) };
        if let Some(before) = cause.or(context) {
            seen.push(before);
            open.push(found.len());
            found[at].before = Some(found.len());
            found.push(Found::new(cx, before, ends, cause.is_some(), depth));
        }
        for error in core::mem::take(&mut found[at].group) {
            seen.push(error);
            open.push(found.len());
            let inner = found.len();
            // Nobody sees what is deeper, but Python looks at it too.
            if depth < traceback::DEPTH {
                found[at].inner.push(inner);
            }
            found.push(Found::new(cx, error, false, false, depth + 1));
        }
    }
    chain(&mut found, 0)
}

/// An exception somewhere in a traceback. The numbers are places in the list of all of them.
struct Found {
    error: Exception,
    ends: bool,
    /// The number of groups around it.
    depth: usize,
    told: Option<Told>,
    before: Option<usize>,
    group: Vec<Exception>,
    inner: Vec<usize>,
}

impl Found {
    fn new(cx: &mut Context, error: Exception, ends: bool, is_cause: bool, depth: usize) -> Found {
        let Layout::Class { name, shown, .. } = &cx.shapes()[error.0.shape_number()].layout else {
            unreachable!("every exception has a class")
        };
        let (ends, group) = (ends && *shown == EXIT, exceptions_of(*shown));
        let start = error.start();
        let trace = error.trace(cx).map_or(&[][..], |trace| trace.ints(cx));
        let first = [start.place.get() as i64];
        let places = first.iter().filter(|&&first| first != 0).chain(trace).map(|p| (p & !ENTERED) as usize).collect();
        let kind = name.clone();
        let (status, message) = match ends {
            true => status_of(start),
            false => (None, message_of(cx, error)),
        };
        let notes = notes_of(cx, error);
        let group = group.map_or(vec![], |place| error.inner(cx, place));
        let mut told = Told { kind, message, notes, places, is_cause, status, inner: vec![] };
        if depth >= traceback::DEPTH && !group.is_empty() {
            // It is shown as a group, without what is in there.
            told.inner.push(vec![]);
        }
        Found { error, ends, depth, told: Some(told), before: None, group, inner: vec![] }
    }
}

/// An exception with those that led to it, the first one first.
fn chain(found: &mut [Found], last: usize) -> Vec<Told> {
    let (mut all, mut next) = (vec![], Some(last));
    while let Some(at) = next {
        let mut told = found[at].told.take().expect("each has one place");
        for inner in core::mem::take(&mut found[at].inner) {
            told.inner.push(chain(found, inner));
        }
        all.push(told);
        next = found[at].before;
    }
    all.reverse();
    all
}

/// The exit status for a `SystemExit`, or a message to print.
fn status_of(exit: &Start) -> (Option<i32>, String) {
    let (text, args) = (exit.text.get(), exit.args.get());
    let args = if args.object().is_none() { None } else { Some(args.str()) };
    let status = match args {
        Some("" | "None" | "False") => Some(0),
        Some("True") => Some(1),
        Some(number) if number.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit()) => {
            // Both types are the same on Windows.
            #[allow(clippy::unnecessary_cast)]
            let status = number.parse::<c_long>().unwrap_or(-1) as i32;
            Some(status)
        }
        _ => None,
    };
    match status {
        Some(status) => (Some(status), String::new()),
        None => (Some(1), format!("{}\n", text.str())),
    }
}

/// The message, with what may have been meant instead of an attribute that isn't there.
fn message_of(cx: &mut Context, error: Exception) -> String {
    let text: String = error.start().text.get().str().into();
    let is_it = |near: &&(usize, Box<str>, Box<str>)| near.0 == error.0.address() && *near.1 == *text;
    if let Some((.., near)) = cx.errors().near.iter().find(is_it) {
        return text + near;
    }
    let Some(answer) = hooks::tell(cx, error.0) else { return text };
    if cx.failure().is_some() {
        cx.forget_failure();
        return "<exception str() failed>".into();
    }
    let message = answer.str().into();
    objects::drop(cx, answer.object());
    message
}
