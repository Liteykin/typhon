//! Writing that stops at each object without a form in JSON, until the program has said what stands
//! for it. Its answer can change everything that is being written, so the levels own their objects,
//! and go through copies of dictionaries, as Python does.

use super::{DEEPEST, IN_PIECES, Level, Problem, Style, Writer, Written};
use crate::lists::{self, List};
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::values::{Fields, Parts, Place, Value};
use crate::{Context, copies, objects};
use alloc::{boxed::Box, vec::Vec};
use core::mem::take as taken;
use typhon_abi::layout::Equality;
use typhon_abi::{Failure, Layout};

/// Everything that is being written, by number, and what was written before the last failure.
#[derive(Default)]
pub struct Unfinished {
    all: Vec<Option<Task>>,
    pub rest: Vec<u8>,
}

struct Task {
    how: i64,
    /// The other parts of the style, which this owns.
    texts: [Ref; 4],
    written: Written<'static>,
    problem: Option<Problem>,
}

/// The answers of [`goes_on`], as `json.py` knows them.
const IS_DONE: i64 = 0;
const HAS_WAITING: i64 = 1;
const HAS_FAILED: i64 = 2;

impl Context {
    pub fn unfinished(&mut self) -> &mut Unfinished {
        self.unfinished.get_or_insert_with(Box::default)
    }
}

/// The number for a new text.
pub fn starts(cx: &mut Context, how: i64, indent: Text, comma: Text, colon: Text, classes: Text) -> i64 {
    let texts = [indent, comma, colon, classes].map(|text| text.object().keep());
    let all = &mut cx.unfinished().all;
    let number = all.iter().position(Option::is_none).unwrap_or(all.len());
    if number == all.len() {
        all.push(None);
    }
    all[number] = Some(Task { how, texts, written: Written::default(), problem: None });
    number as i64
}

/// Writes the first item of a list, either as the whole value or for the object that waits. Adds
/// the next object that waits to the list.
pub fn goes_on(cx: &mut Context, number: i64, values: Ref) -> i64 {
    let task = task(cx, number);
    let (how, texts, written) = (task.how, task.texts.map(Text::of), taken(&mut task.written));
    let mut writer = Writer { style: Style::new(how, texts.each_ref()), written };
    // The value stays where it is when the list gets another item.
    let list = List::of(cx, values).expect("its type says that it is one");
    let has_room = lists::make_room(cx, list);
    let place = Parts::of(cx, values).next(cx).expect("it has one item");
    let result = if !has_room {
        Err((Failure::OutOfMemory, Failure::OutOfMemory.message().into()))
    } else if writer.is_again(cx, place) {
        Err(writer.circle())
    } else {
        writer.all(cx, place)
    };
    let result = result.and_then(|waiting| match waiting {
        Some(place) => writer.wait(cx, place, values).map(|()| HAS_WAITING),
        None => Ok(IS_DONE),
    });
    let written = writer.written;
    let task = self::task(cx, number);
    task.written = written;
    result.unwrap_or_else(|problem| {
        task.problem = Some(problem);
        HAS_FAILED
    })
}

fn task(cx: &mut Context, number: i64) -> &mut Task {
    cx.unfinished().all[number as usize].as_mut().expect("it was started")
}

/// Moves what was written since the last time to a list.
pub fn take(cx: &mut Context, number: i64, into: List) {
    let task = task(cx, number);
    let (out, mut cuts) = (taken(&mut task.written.out), taken(&mut task.written.cuts));
    if task.how & IN_PIECES == 0 {
        cuts.push(out.len());
    }
    let mut start = 0;
    for end in cuts {
        let piece = text::of_bytes(cx, &out[start..end]);
        if !lists::push_text(cx, into, Text::of(piece)) {
            return cx.fail(Failure::OutOfMemory);
        }
        start = end;
    }
}

/// Raises what went wrong, if something did.
pub fn fails(cx: &mut Context, number: i64) {
    if let Some((failure, message)) = task(cx, number).problem.take() {
        cx.fail_with(failure, message);
    }
}

pub fn ends(cx: &mut Context, number: i64) {
    if let Some(mut task) = cx.unfinished().all[number as usize].take() {
        task.written.close(cx, task.how);
        task.texts.into_iter().for_each(|text| objects::drop(cx, text));
    }
}

impl Writer<'_, '_> {
    /// Whether the program gave the object back that it should replace. Objects without an identity
    /// can only be compared.
    fn is_again(&self, cx: &mut Context, place: Place) -> bool {
        let Some(&Level::Replaced(waiting)) = self.written.open.last() else { return false };
        let fields = match place.value(cx) {
            Some(Value::Fields(fields)) => fields,
            Some(Value::Object(object)) if let Some(fields) = Fields::of(cx, object) => fields,
            _ => return false,
        };
        let layout = &cx.shapes()[fields.shape_number()].layout;
        matches!(layout, Layout::Class { equality: Equality::Copies, .. })
            && Fields::of(cx, waiting).is_some_and(|waiting| fields.is_same(cx, waiting))
    }

    /// Adds an object to a list, and notes that it waits.
    fn wait(&mut self, cx: &mut Context, place: Place, values: Ref) -> Result<(), Problem> {
        let object = match place.value(cx) {
            Some(Value::Fields(fields)) => fields.copied(cx),
            Some(Value::Object(object)) => object.keep(),
            _ => unreachable!("everything else has a form"),
        };
        if self.written.open.len() >= DEEPEST {
            objects::drop(cx, object);
            return Err((Failure::TooDeep, Failure::TooDeep.message().into()));
        }
        if let Err(problem) = self.mark(object) {
            objects::drop(cx, object);
            return Err(problem);
        }
        self.written.open.push(Level::Replaced(object));
        let list = List::of(cx, values).expect("its type says that it is one");
        let is_there = lists::blank(cx, list).is_some_and(|to| copies::put_as_it_is(cx, place, to));
        is_there.then_some(()).ok_or_else(|| (Failure::NotYet, "passing such an object to `default`".into()))
    }
}
