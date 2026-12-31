//! `pickle.dumps`: writes a value in the format of CPython, byte by byte like its C version.
//!
//! Values can be nested as deeply as memory allows, so nothing here calls itself.

use crate::lists::List;
use crate::objects::Ref;
use crate::text::Text;
use crate::values::{Fields, Part, Parts, Place, Value};
use crate::word::{self, Whole};
use crate::{Context, bytes, memos, objects};
use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};
use typhon_abi::{Failure, Layout, Shape, Type};

/// A frame ends as soon as it has this many bytes, and larger texts get no frame.
const FRAME: usize = 64 * 1024;
/// How many items one operation adds to a list, a dictionary or a set.
const BATCH: usize = 1000;

/// A type of the program, with the numbers of the types inside of it.
pub enum Form<'t> {
    None,
    Int,
    Float,
    Bool,
    Text,
    Bytes(usize),
    ByteArray(usize),
    List(usize, usize),
    /// A tuple of any length.
    Row(usize, usize),
    Tuple(Type, Vec<usize>),
    Dict(usize, usize, usize),
    Set(usize, usize),
    /// What is in its place, its class, and the type of the set inside of it.
    Frozen(usize, usize, usize),
    Union(Vec<usize>),
    /// The classes that an object can have, and what is in its place.
    Object(Type, Vec<usize>),
    Class(Class<'t>),
    /// Something that no pickle has.
    Other,
}

pub struct Class<'t> {
    pub shape: usize,
    pub module: &'t str,
    pub name: &'t str,
    /// Whether it is a named tuple.
    pub is_tuple: bool,
    pub fields: Vec<(&'t str, usize)>,
}

/// Reads the table that the compiler wrote, with one type in each line. See `pickled.rs` there.
pub fn forms(table: &str) -> Vec<Form<'_>> {
    table.lines().map(form).collect()
}

fn form(line: &str) -> Form<'_> {
    let mut words = line.split(' ');
    let kind = words.next().unwrap_or_default();
    let number = |word: Option<&str>| word.and_then(|word| word.parse().ok()).expect("the compiler wrote a number");
    let mut next = || number(words.next());
    match kind {
        "n" => Form::None,
        "i" => Form::Int,
        "f" => Form::Float,
        "b" => Form::Bool,
        "s" => Form::Text,
        "B" => Form::Bytes(next()),
        "A" => Form::ByteArray(next()),
        "L" => Form::List(next(), next()),
        "R" => Form::Row(next(), next()),
        "D" => Form::Dict(next(), next(), next()),
        "S" => Form::Set(next(), next()),
        "F" => Form::Frozen(next(), next(), next()),
        "T" | "C" => {
            let code = next();
            let shape = Shape((code / 2 - 4) as u16);
            let ty = if code % 2 == 0 { Type::Ref(shape) } else { Type::Value(shape) };
            let inside = words.map(|word| number(Some(word))).collect();
            if kind == "T" { Form::Tuple(ty, inside) } else { Form::Object(ty, inside) }
        }
        "U" => Form::Union(words.map(|word| number(Some(word))).collect()),
        "O" | "N" => {
            let shape = next();
            let [module, name] = [(); 2].map(|()| words.next().expect("every class has a name"));
            let field = |word: &'_ str| word.split_once(':').map(|(_, ty)| number(Some(ty)));
            let fields = words.map(|word| (word.split(':').next().unwrap_or_default(), field(word).unwrap_or(0)));
            Form::Class(Class { shape, module, name, is_tuple: kind == "N", fields: fields.collect() })
        }
        _ => Form::Other,
    }
}

/// What is written again when it comes up again. CPython has some texts and bytes only once,
/// however many places they come from.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Known {
    Object(usize),
    Text(String),
    Bytes(Vec<u8>),
    Class(usize),
    Global(&'static str),
}

/// What is left to write. The last one comes first.
enum Task<'s, 't> {
    Value(Place<'s>),
    /// The name of an attribute.
    Name(&'t str),
    Plain(&'static [u8]),
    /// Gives a number to what was just written, by which it can come up again.
    Note(Option<Known>),
    /// Items one after the other, without anything between them.
    Parts(Parts<'s>, usize),
    Items(Items<'s>),
}

/// The items of something that was written without them.
struct Items<'s> {
    parts: Parts<'s>,
    kind: Kind,
    /// How many there are, and how many of them were written.
    count: usize,
    done: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    List,
    Dict,
    Set,
}

struct Writer<'s, 't> {
    out: Vec<u8>,
    protocol: i64,
    has_frames: bool,
    /// Where the open frame starts, if there is one.
    frame: Option<usize>,
    /// What was written already, by its number.
    known: BTreeMap<Known, usize>,
    /// How many numbers there are, also for what nobody can find again.
    count: usize,
    classes: BTreeMap<usize, Class<'t>>,
    tasks: Vec<Task<'s, 't>>,
}

type Written = Result<(), (Failure, String)>;

/// The bytes for the only item of a list. A `Pickler` has a number for what it remembers, and others have 0.
pub fn write(cx: &mut Context, list: List, protocol: i64, number: i64, types: Text) -> Ref {
    let classes = forms(types.str()).into_iter().filter_map(|form| match form {
        Form::Class(class) => Some((class.shape, class)),
        // It has no module here, which tells it from a class of the program.
        Form::Frozen(_, shape, _) => {
            Some((shape, Class { shape, module: "", name: "frozenset", is_tuple: false, fields: vec![] }))
        }
        _ => None,
    });
    let place = Parts::of(cx, list.object()).next(cx).expect("there is one item");
    let mut memo = memos::take(cx, number);
    let earlier = memo.count;
    let mut writer = Writer {
        out: vec![0x80, protocol as u8],
        protocol,
        has_frames: protocol >= 4,
        frame: None,
        known: core::mem::take(&mut memo.written),
        count: memo.count,
        classes: classes.collect(),
        tasks: vec![Task::Plain(b"."), Task::Value(place)],
    };
    let mut result = Ok(());
    while let (Ok(()), Some(task)) = (&result, writer.tasks.pop()) {
        result = writer.run(cx, task);
    }
    writer.end_frame();
    let Writer { out, known, count, .. } = writer;
    if number > 0 {
        let object = |(known, &number): (&Known, &usize)| match known {
            Known::Object(address) if number >= earlier => Some(objects::at_address(*address as i64).keep()),
            _ => None,
        };
        memo.held.extend(known.iter().filter_map(object));
        (memo.written, memo.count) = (known, count);
        memos::give(cx, number, memo);
    }
    if let Err((failure, message)) = result {
        cx.fail_with(failure, message);
        return Ref::NONE;
    }
    bytes::new(cx, out.len(), |all| all.copy_from_slice(&out))
}

impl<'s, 't> Writer<'s, 't> {
    fn run(&mut self, cx: &mut Context, task: Task<'s, 't>) -> Written {
        match task {
            Task::Value(place) => {
                self.boundary();
                return self.value(cx, place);
            }
            Task::Name(name) => {
                self.boundary();
                self.text(Known::Text(name.into()), name);
            }
            Task::Plain(text) => self.add(text),
            Task::Note(known) => self.note(known),
            Task::Parts(mut parts, left) => {
                if left > 0 {
                    let place = parts.next(cx).expect("it was counted");
                    self.tasks.extend([Task::Parts(parts, left - 1), Task::Value(place)]);
                }
            }
            Task::Items(items) => self.items(cx, items),
        }
        Ok(())
    }

    fn add(&mut self, text: &[u8]) {
        if self.has_frames && self.frame.is_none() {
            self.frame = Some(self.out.len());
            self.out.extend([0; 9]);
        }
        self.out.extend(text);
    }

    /// Before each value there can be a new frame.
    fn boundary(&mut self) {
        if self.frame.is_some_and(|start| self.out.len() - start - 9 >= FRAME) {
            self.end_frame();
        }
    }

    fn end_frame(&mut self) {
        let Some(start) = self.frame.take() else { return };
        let size = self.out.len() - start - 9;
        if size < 4 {
            self.out.drain(start..start + 9);
            return;
        }
        self.out[start] = 0x95;
        self.out[start + 1..start + 9].copy_from_slice(&(size as u64).to_le_bytes());
    }

    /// Something with its size before it.
    fn sized(&mut self, (short, long, longest): (Option<u8>, u8, u8), text: &[u8]) {
        let size = text.len();
        let mut head = vec![];
        match (short, u32::try_from(size)) {
            (Some(short), Ok(size @ ..=255)) => head.extend([short, size as u8]),
            (_, Ok(size)) => {
                head.push(long);
                head.extend(size.to_le_bytes());
            }
            _ => {
                head.push(longest);
                head.extend((size as u64).to_le_bytes());
            }
        }
        let is_large = size >= FRAME && self.has_frames;
        if is_large {
            self.end_frame();
            self.has_frames = false;
        }
        self.add(&head);
        self.add(text);
        self.has_frames |= is_large;
    }

    fn note(&mut self, known: Option<Known>) {
        let number = self.count;
        self.count += 1;
        if let Some(known) = known {
            self.known.insert(known, number);
        }
        match (self.protocol, u8::try_from(number)) {
            (4.., _) => self.add(b"\x94"),
            (_, Ok(number)) => self.add(&[b'q', number]),
            _ => {
                self.add(b"r");
                self.add(&(number as u32).to_le_bytes());
            }
        }
    }

    /// Writes the number of something, if it has one.
    fn is_known(&mut self, known: &Known) -> bool {
        let Some(&number) = self.known.get(known) else { return false };
        match u8::try_from(number) {
            Ok(number) => self.add(&[b'h', number]),
            Err(_) => {
                self.add(b"j");
                self.add(&(number as u32).to_le_bytes());
            }
        }
        true
    }

    fn text(&mut self, known: Known, text: &str) {
        if !self.is_known(&known) {
            self.sized(((self.protocol >= 4).then_some(0x8c), b'X', 0x8d), text.as_bytes());
            self.note(Some(known));
        }
    }

    fn global(&mut self, known: Known, module: &str, name: &str) {
        if self.is_known(&known) {
            return;
        }
        if self.protocol >= 4 {
            for text in [module, name] {
                self.boundary();
                self.text(Known::Text(text.into()), text);
            }
            self.add(b"\x93");
        } else {
            let module = if module == "builtins" && self.protocol < 3 { "__builtin__" } else { module };
            self.add(format!("c{module}\n{name}\n").as_bytes());
        }
        self.note(Some(known));
    }

    fn built_in(&mut self, name: &'static str) {
        self.boundary();
        self.global(Known::Global(name), "builtins", name);
    }

    fn value(&mut self, cx: &mut Context, place: Place<'s>) -> Written {
        match place.value(cx) {
            None => self.add(b"N"),
            Some(Value::Bool(value)) => self.add(if value { b"\x88" } else { b"\x89" }),
            Some(Value::Int(value)) => self.int(value),
            Some(Value::Float(value)) => {
                self.add(b"G");
                self.add(&value.to_be_bytes());
            }
            Some(Value::Text(text)) => self.text(self.known_text(text), text.str()),
            Some(Value::Fields(fields)) => {
                let parts = Parts::inside(cx, fields);
                return self.start(cx, parts, Some(fields), None);
            }
            Some(Value::Object(object)) => {
                let known = Known::Object(object.address());
                if !self.is_known(&known) {
                    let (parts, fields) = (Parts::of(cx, object), Fields::of(cx, object));
                    return self.start(cx, parts, fields, Some(known));
                }
            }
        }
        Ok(())
    }

    /// What makes a text the same as another one. CPython has each letter up to `ÿ` only once,
    /// and each text in the code.
    fn known_text(&self, whole: Text) -> Known {
        let (object, text) = (whole.object(), whole.str());
        let mut letters = text.chars();
        let is_short = letters.next().is_none_or(|letter| letter <= '\u{ff}') && letters.next().is_none();
        if is_short || object.is_forever() { Known::Text(text.into()) } else { Known::Object(object.address()) }
    }

    fn int(&mut self, value: Whole) {
        match value {
            Whole::Plain(value @ 0..=0xff) => self.add(&[b'K', value as u8]),
            Whole::Plain(value @ 0..=0xffff) => self.add(&[b'M', value as u8, (value >> 8) as u8]),
            Whole::Plain(value) if i32::try_from(value).is_ok() => {
                self.add(b"J");
                self.add(&(value as i32).to_le_bytes());
            }
            Whole::Plain(value) => {
                let all = value.to_le_bytes();
                self.long(&all, value < 0);
            }
            Whole::Large(value) => {
                let mut one = 0;
                let (limbs, is_negative) = word::parts(&value, &mut one);
                let mut all: Vec<u8> = limbs.iter().flat_map(|limb| limb.to_le_bytes()).collect();
                all.push(0);
                if is_negative {
                    // The two's complement: everything turned around, and one more.
                    let mut carry = true;
                    for byte in &mut all {
                        let (sum, is_over) = (!*byte).overflowing_add(carry.into());
                        (*byte, carry) = (sum, is_over);
                    }
                }
                self.long(&all, is_negative);
            }
        }
    }

    /// An int in as few bytes as its sign allows, from the last to the first.
    fn long(&mut self, all: &[u8], is_negative: bool) {
        let filler = if is_negative { 0xff } else { 0 };
        let mut size = all.len();
        while size > 1 && all[size - 1] == filler && (all[size - 2] >= 0x80) == is_negative {
            size -= 1;
        }
        match u8::try_from(size) {
            Ok(short) => self.add(&[0x8a, short]),
            Err(_) => {
                self.add(b"\x8b");
                self.add(&(size as u32).to_le_bytes());
            }
        }
        self.add(&all[..size]);
    }

    /// Something with parts. Those come later.
    fn start(
        &mut self,
        cx: &mut Context,
        parts: Parts<'s>,
        fields: Option<Fields<'s>>,
        known: Option<Known>,
    ) -> Written {
        let count = parts.count();
        match &parts.shape().layout {
            Layout::Row(Type::Byte) | Layout::List(Type::Byte) => {
                let (all, can_change) = bytes::in_object(cx, parts.object()).expect("its items are bytes");
                if !can_change {
                    let is_in_code = parts.object().is_forever();
                    self.bytes(all, if is_in_code { Some(Known::Bytes(all.into())) } else { known });
                    return Ok(());
                }
                if self.protocol >= 5 {
                    self.add(b"\x96");
                    self.add(&(all.len() as u64).to_le_bytes());
                    self.add(all);
                } else if self.protocol < 3 {
                    return Err((Failure::NotYet, "writing a `bytearray` in protocol 2 is not supported yet".into()));
                } else {
                    self.built_in("bytearray");
                    self.boundary();
                    self.bytes(all, None);
                    self.add(b"\x85");
                    self.note(None);
                    self.add(b"R");
                }
                self.note(known);
            }
            Layout::List(_) => {
                self.add(b"]");
                self.note(known);
                self.tasks.push(Task::Items(Items { parts, kind: Kind::List, count, done: 0 }));
            }
            Layout::Dict(..) => {
                self.add(b"}");
                self.note(known);
                self.tasks.push(Task::Items(Items { parts, kind: Kind::Dict, count: count / 2, done: 0 }));
            }
            Layout::Set(_) if self.protocol >= 4 => {
                self.add(b"\x8f");
                self.note(known);
                self.tasks.push(Task::Items(Items { parts, kind: Kind::Set, count, done: 0 }));
            }
            Layout::Set(_) => self.called("set", parts, known),
            Layout::Row(_) | Layout::Tuple(_) => self.tuple(parts, count, known),
            Layout::Class { name, .. } => {
                return self.object(cx, fields.expect("objects have attributes"), known, name);
            }
            _ => unreachable!("the caller looked into those"),
        }
        Ok(())
    }

    fn bytes(&mut self, all: &[u8], known: Option<Known>) {
        // CPython has only one `bytes` without anything in it, and one for each byte.
        let known = if all.len() < 2 { Some(Known::Bytes(all.into())) } else { known };
        if known.as_ref().is_some_and(|known| self.is_known(known)) {
            return;
        }
        if self.protocol >= 3 {
            self.sized((Some(b'C'), b'B', 0x8e), all);
        } else if all.is_empty() {
            self.built_in("bytes");
            self.add(b")R");
        } else {
            self.global(Known::Global("encode"), "_codecs", "encode");
            let text: String = all.iter().map(|&byte| byte as char).collect();
            let is_letter = text.chars().nth(1).is_none();
            match is_letter {
                true => self.text(Known::Text(text.clone()), &text),
                false => {
                    self.sized((None, b'X', 0x8d), text.as_bytes());
                    self.note(None);
                }
            }
            self.text(Known::Text("latin1".into()), "latin1");
            self.add(b"\x86");
            self.note(None);
            self.add(b"R");
        }
        self.note(known);
    }

    fn tuple(&mut self, parts: Parts<'s>, count: usize, known: Option<Known>) {
        let end: &[u8] = match count {
            0 => return self.add(b")"),
            1 => b"\x85",
            2 => b"\x86",
            3 => b"\x87",
            _ => b"t",
        };
        if count > 3 {
            self.add(b"(");
        }
        self.tasks.extend([Task::Note(known), Task::Plain(end), Task::Parts(parts, count)]);
    }

    /// `set([1, 2])`, which older versions of the format need.
    fn called(&mut self, name: &'static str, parts: Parts<'s>, known: Option<Known>) {
        self.built_in(name);
        self.add(b"]");
        self.note(None);
        let count = parts.count();
        self.tasks.extend([Task::Note(known), Task::Plain(b"R"), Task::Note(None), Task::Plain(b"\x85")]);
        self.tasks.push(Task::Items(Items { parts, kind: Kind::List, count, done: 0 }));
    }

    fn object(&mut self, cx: &mut Context, fields: Fields<'s>, known: Option<Known>, name: &str) -> Written {
        let shape = fields.shape_number();
        // These are all attributes, also those that `print` doesn't show.
        let all = Part::all(cx, shape);
        let Some(class) = self.classes.get(&shape) else {
            let name = crate::errors::short(name);
            return Err((Failure::NotYet, format!("writing a `{name}` with `pickle` is not supported yet")));
        };
        if class.module.is_empty() {
            // It is a set that nobody can change, and its items are the first attribute.
            let Some(Value::Object(set)) = fields.part(all[0]).value(cx) else { unreachable!("it has its items") };
            let parts = Parts::of(cx, set);
            if self.protocol < 4 {
                self.called("frozenset", parts, known);
                return Ok(());
            }
            self.add(b"(");
            let count = parts.count();
            self.tasks.extend([Task::Note(known), Task::Plain(b"\x91"), Task::Parts(parts, count)]);
            return Ok(());
        }
        let (module, name, is_tuple) = (class.module, class.name, class.is_tuple);
        let names: Vec<&str> = class.fields.iter().map(|field| field.0).collect();
        let values: Vec<Task> = all.into_iter().map(|part| Task::Value(fields.part(part))).collect();
        self.boundary();
        self.global(Known::Class(shape), module, name);
        self.boundary();
        if is_tuple {
            let (start, end): (&[u8], &[u8]) = match values.len() {
                0 => (b")", b""),
                1 => (b"", b"\x85"),
                2 => (b"", b"\x86"),
                3 => (b"", b"\x87"),
                _ => (b"(", b"t"),
            };
            self.add(start);
            self.tasks.extend([Task::Note(known), Task::Plain(b"\x81")]);
            if !end.is_empty() {
                self.tasks.extend([Task::Note(None), Task::Plain(end)]);
            }
            self.tasks.extend(values.into_iter().rev());
            return Ok(());
        }
        self.add(b")\x81");
        self.note(known);
        let (start, end): (&[u8], &[u8]) = match names.len() {
            0 => return Ok(()),
            1 => (b"", b"s"),
            _ => (b"(", b"u"),
        };
        self.boundary();
        self.add(b"}");
        self.note(None);
        self.add(start);
        self.tasks.extend([Task::Plain(b"b"), Task::Plain(end)]);
        for (name, value) in names.into_iter().zip(values).rev() {
            self.tasks.extend([value, Task::Name(name)]);
        }
        Ok(())
    }

    /// Starts with the next item, and leaves the others for later.
    fn items(&mut self, cx: &mut Context, mut items: Items<'s>) {
        let Items { count, done, .. } = items;
        if done == count {
            return;
        }
        let is_alone = done % BATCH == 0 && count - done == 1 && items.kind != Kind::Set;
        let end: &[u8] = match (items.kind, is_alone) {
            (Kind::Set, _) => b"\x90",
            (Kind::List, true) => b"a",
            (Kind::List, false) => b"e",
            (_, true) => b"s",
            (_, false) => b"u",
        };
        if done % BATCH == 0 && !is_alone {
            self.add(b"(");
        }
        let first = Task::Value(items.parts.next(cx).expect("it was counted"));
        let is_dict = items.kind == Kind::Dict;
        let second = is_dict.then(|| Task::Value(items.parts.next(cx).expect("every key has a value")));
        items.done += 1;
        let ends = items.done == count || items.done.is_multiple_of(BATCH);
        self.tasks.push(Task::Items(items));
        self.tasks.extend(ends.then_some(Task::Plain(end)));
        self.tasks.extend(second);
        self.tasks.push(first);
    }
}
