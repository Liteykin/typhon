//! `pickle.loads`: reads what a pickle has, and then makes objects of the types that the program
//! expects there. Nothing in a pickle can call anything.

use crate::json::enter;
use crate::lists::{self, List};
use crate::memos::{self, Kept};
use crate::objects::{self, Ref};
use crate::pickling::{Form, forms};
use crate::room::Room;
use crate::text::{self, Text};
use crate::values::{NewPlace, new_places};
use crate::{Context, maps, word};
use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};
use typhon_abi::{Failure, Shape, Type};

/// How deep values can be nested. CPython reads any depth, but can't write that much.
const DEEPEST: usize = 20_000;

/// What a pickle has in one place. Others stand there by their numbers.
#[derive(Clone)]
enum Node<'d> {
    None,
    Bool(bool),
    Int(i64),
    /// An int with more than 64 bits, and whether it is below zero.
    Large(Vec<u64>, bool),
    Float(f64),
    Text(&'d str),
    Bytes(Vec<u8>),
    ByteArray(Vec<u8>),
    List(Vec<usize>),
    Tuple(Vec<usize>),
    Dict(Vec<(usize, usize)>),
    Set(Vec<usize>),
    Frozen(Vec<usize>),
    /// Something with a name in a module.
    Global(String, String),
    /// An object, by its class, what the class was called with, and its attributes.
    Object(usize, usize, Option<usize>),
}

enum Stop {
    /// The data ends too early: before the next operation, or inside of one.
    End,
    Cut,
    /// The message of an `UnpicklingError`, or of a `ValueError`.
    Wrong(String),
    Value(String),
    /// Something that CPython can do.
    NotYet(String),
    Failure(Failure),
}

type Read<T> = Result<T, Stop>;

struct Reader<'d> {
    data: &'d [u8],
    at: usize,
    nodes: Vec<Node<'d>>,
    stack: Vec<usize>,
    /// How large the stack was at each open bracket.
    marks: Vec<usize>,
    memo: BTreeMap<usize, usize>,
    /// What an `Unpickler` has from earlier pickles.
    earlier: &'d BTreeMap<usize, Kept>,
    /// How many places both have.
    count: usize,
}

/// Reads a value into a list for one. Returns `.` and how many bytes that took, or a letter for
/// what is wrong, and a message.
pub fn read(cx: &mut Context, data: List, list: List, number: i64, types: Text) -> Ref {
    let data = data.bytes(cx);
    let mut kept = memos::take(cx, number);
    let earlier = &kept.read;
    let count = earlier.len();
    let mut reader =
        Reader { data, at: 0, nodes: vec![], stack: vec![], marks: vec![], memo: BTreeMap::new(), earlier, count };
    let result = reader.all().and_then(|node| {
        let mut maker =
            Maker { nodes: &reader.nodes, forms: forms(types.str()), made: BTreeMap::new(), fits: BTreeMap::new() };
        let place = lists::blank(cx, list).ok_or(Stop::Failure(Failure::OutOfMemory))?;
        maker.fill(cx, node, 0, place, 0)
    });
    let size = reader.at;
    if number > 0 {
        // A pickle that ends too early is read again from its start.
        let new = reader.memo.iter().filter(|_| result.is_ok()).map(|(&place, &node)| (place, reader.kept(node)));
        let new: Vec<(usize, Kept)> = new.collect();
        kept.read.extend(new);
        memos::give(cx, number, kept);
    }
    let answer = match result {
        Ok(()) => format!(".{size}"),
        Err(Stop::End) => "E".into(),
        Err(Stop::Cut) => "T".into(),
        Err(Stop::Wrong(message)) => format!("U{message}"),
        Err(Stop::Value(message)) => format!("V{message}"),
        Err(Stop::NotYet(message)) => {
            cx.fail_with(Failure::NotYet, message);
            String::new()
        }
        Err(Stop::Failure(failure)) => {
            cx.fail::<()>(failure);
            String::new()
        }
    };
    text::new(cx, &[&answer])
}

impl<'d> Reader<'d> {
    fn take(&mut self, count: usize) -> Read<&'d [u8]> {
        let part = self.data.get(self.at..).and_then(|rest| rest.get(..count)).ok_or(Stop::Cut)?;
        self.at += count;
        Ok(part)
    }

    /// A number in some bytes, from the last to the first.
    fn number(&mut self, count: usize) -> Read<usize> {
        let part = self.take(count)?;
        Ok(part.iter().rev().fold(0, |all, &byte| all << 8 | usize::from(byte)))
    }

    /// The rest of the line.
    fn line(&mut self) -> Read<&'d str> {
        let rest = &self.data[self.at..];
        let end = rest.iter().position(|&byte| byte == b'\n').ok_or(Stop::Cut)?;
        self.at += end + 1;
        core::str::from_utf8(&rest[..end]).map_err(|_| Stop::NotYet("odd letters in a pickle".into()))
    }

    fn push(&mut self, node: Node<'d>) {
        self.stack.push(self.nodes.len());
        self.nodes.push(node);
    }

    fn pop(&mut self) -> Read<usize> {
        let bottom = self.marks.last().copied().unwrap_or(0);
        if self.stack.len() <= bottom {
            return Err(Stop::Wrong(match self.marks.is_empty() {
                true => "unpickling stack underflow".into(),
                false => "unexpected MARK found".into(),
            }));
        }
        Ok(self.stack.pop().expect("there is one"))
    }

    /// Everything since the last open bracket.
    fn since_mark(&mut self) -> Read<Vec<usize>> {
        let mark = self.marks.pop().ok_or(Stop::Wrong("could not find MARK".into()))?;
        Ok(self.stack.split_off(mark))
    }

    fn top(&mut self) -> Read<usize> {
        let top = self.pop()?;
        self.stack.push(top);
        Ok(top)
    }

    /// Gives a number to what is on top.
    fn remember(&mut self, place: usize) -> Read<()> {
        let top = self.top()?;
        let is_new = self.memo.insert(place, top).is_none() && !self.earlier.contains_key(&place);
        self.count += usize::from(is_new);
        Ok(())
    }

    fn string(&mut self, size: usize) -> Read<()> {
        let text = core::str::from_utf8(self.take(size)?);
        self.push(Node::Text(text.map_err(|_| Stop::NotYet("half of a surrogate pair in a pickle".into()))?));
        Ok(())
    }

    fn all(&mut self) -> Read<usize> {
        loop {
            let &letter = self.data.get(self.at).ok_or(Stop::End)?;
            self.at += 1;
            match letter {
                0x80 => {
                    let version = self.number(1)?;
                    if version > 5 {
                        return Err(Stop::Value(format!("unsupported pickle protocol: {version}")));
                    }
                }
                0x95 => {
                    let size = self.number(8)?;
                    // Everything in it has to be there. Its end says nothing else.
                    if self.data.len() - self.at < size {
                        return Err(Stop::Cut);
                    }
                }
                b'.' => return self.pop(),
                b'N' => self.push(Node::None),
                0x88 => self.push(Node::Bool(true)),
                0x89 => self.push(Node::Bool(false)),
                b'K' => {
                    let value = self.number(1)?;
                    self.push(Node::Int(value as i64));
                }
                b'M' => {
                    let value = self.number(2)?;
                    self.push(Node::Int(value as i64));
                }
                b'J' => {
                    let value = self.number(4)?;
                    self.push(Node::Int(value as u32 as i32 as i64));
                }
                0x8a | 0x8b => {
                    let size = self.number(if letter == 0x8a { 1 } else { 4 })?;
                    let part = self.take(size)?;
                    self.push(int_of(part));
                }
                b'I' => {
                    let line = self.line()?;
                    let value =
                        line.trim().parse().map_err(|_| Stop::NotYet(format!("the int {line:?} in a pickle")))?;
                    self.push(match line {
                        "00" => Node::Bool(false),
                        "01" => Node::Bool(true),
                        _ => Node::Int(value),
                    });
                }
                b'G' => {
                    let part = self.take(8)?.try_into().expect("these are 8 bytes");
                    self.push(Node::Float(f64::from_be_bytes(part)));
                }
                0x8c => {
                    let size = self.number(1)?;
                    self.string(size)?;
                }
                b'X' => {
                    let size = self.number(4)?;
                    self.string(size)?;
                }
                0x8d => {
                    let size = self.number(8)?;
                    self.string(size)?;
                }
                b'C' | b'B' | 0x8e | 0x96 => {
                    let size = self.number(match letter {
                        b'C' => 1,
                        b'B' => 4,
                        _ => 8,
                    })?;
                    let part = self.take(size)?.to_vec();
                    self.push(if letter == 0x96 { Node::ByteArray(part) } else { Node::Bytes(part) });
                }
                b'(' => self.marks.push(self.stack.len()),
                b'0' => _ = self.pop()?,
                b'1' => _ = self.since_mark()?,
                b')' => self.push(Node::Tuple(vec![])),
                b'\x85'..=b'\x87' => {
                    let mut parts = vec![];
                    for _ in 0..letter - 0x84 {
                        parts.insert(0, self.pop()?);
                    }
                    self.push(Node::Tuple(parts));
                }
                b't' => {
                    let parts = self.since_mark()?;
                    self.push(Node::Tuple(parts));
                }
                b']' => self.push(Node::List(vec![])),
                b'}' => self.push(Node::Dict(vec![])),
                0x8f => self.push(Node::Set(vec![])),
                b'l' => {
                    let parts = self.since_mark()?;
                    self.push(Node::List(parts));
                }
                0x91 => {
                    let parts = self.since_mark()?;
                    self.push(Node::Frozen(parts));
                }
                b'd' => {
                    let parts = self.since_mark()?;
                    self.push(Node::Dict(pairs(&parts)?));
                }
                b'a' => {
                    let item = self.pop()?;
                    self.extend(vec![item])?;
                }
                b'e' | 0x90 => {
                    let items = self.since_mark()?;
                    self.extend(items)?;
                }
                b's' => {
                    let value = self.pop()?;
                    let key = self.pop()?;
                    self.extend(vec![key, value])?;
                }
                b'u' => {
                    let items = self.since_mark()?;
                    self.extend(items)?;
                }
                0x94 => {
                    self.remember(self.count)?;
                }
                b'p'..=b'r' => {
                    let place = self.place(letter, (b'q', b'r'))?;
                    self.remember(place)?;
                }
                b'h' | b'j' | b'g' => {
                    let place = self.place(letter, (b'h', b'j'))?;
                    match (self.memo.get(&place), self.earlier.get(&place)) {
                        (Some(&found), _) => self.stack.push(found),
                        (None, Some(Kept::Text(text))) => self.push(Node::Text(text)),
                        (None, Some(Kept::Bytes(bytes))) => self.push(Node::Bytes(bytes.clone())),
                        (None, Some(Kept::Global(module, name))) => {
                            self.push(Node::Global(module.clone(), name.clone()));
                        }
                        (None, Some(Kept::Object)) => {
                            return Err(Stop::NotYet("an object from an earlier pickle".into()));
                        }
                        (None, None) => return Err(Stop::Wrong(format!("Memo value not found at index {place}"))),
                    }
                }
                b'c' => {
                    let (module, name) = (self.line()?, self.line()?);
                    let module = if module == "__builtin__" { "builtins" } else { module };
                    self.push(Node::Global(module.into(), name.into()));
                }
                0x93 => {
                    let (name, module) = (self.pop()?, self.pop()?);
                    let [module, name] = [module, name].map(|node| self.text_of(node));
                    let (Some(module), Some(name)) = (module, name) else {
                        return Err(Stop::Wrong("STACK_GLOBAL requires str".into()));
                    };
                    self.push(Node::Global(module, name));
                }
                0x81 => {
                    let (arguments, class) = (self.pop()?, self.pop()?);
                    self.push(Node::Object(class, arguments, None));
                }
                b'R' => {
                    let (arguments, function) = (self.pop()?, self.pop()?);
                    let made = self.called(function, arguments)?;
                    self.push(made);
                }
                b'b' => {
                    let (state, object) = (self.pop()?, self.top()?);
                    match &mut self.nodes[object] {
                        Node::Object(.., known @ None) => *known = Some(state),
                        _ => return Err(self.unsupported(letter)),
                    }
                }
                _ if b"FLSUTVPQioOI2".contains(&letter) || (0x82..=0x84).contains(&letter) || letter == 0x92 => {
                    return Err(self.unsupported(letter));
                }
                0x97 | 0x98 => return Err(self.unsupported(letter)),
                _ => {
                    let shown = match letter {
                        b' '..=b'~' if !matches!(letter, b'\'' | b'\\') => format!("'{}'", letter as char),
                        _ => format!("'\\x{letter:02x}'"),
                    };
                    return Err(Stop::Wrong(format!("invalid load key, {shown}.")));
                }
            }
        }
    }

    /// What the next pickle can use of this one.
    fn kept(&self, node: usize) -> Kept {
        match &self.nodes[node] {
            Node::Text(text) => Kept::Text((*text).into()),
            Node::Bytes(bytes) => Kept::Bytes(bytes.clone()),
            Node::Global(module, name) => Kept::Global(module.clone(), name.clone()),
            _ => Kept::Object,
        }
    }

    fn unsupported(&self, letter: u8) -> Stop {
        Stop::NotYet(format!("the operation {letter:#04x} in a pickle"))
    }

    /// The number that an operation has: in one byte, in four of them, or written out.
    fn place(&mut self, letter: u8, (short, long): (u8, u8)) -> Read<usize> {
        match letter {
            _ if letter == short => self.number(1),
            _ if letter == long => self.number(4),
            _ => self.line()?.parse().map_err(|_| Stop::NotYet("an odd number in a pickle".into())),
        }
    }

    fn text_of(&self, node: usize) -> Option<String> {
        match &self.nodes[node] {
            Node::Text(text) => Some((*text).into()),
            _ => None,
        }
    }

    /// Adds items to what is on top of the stack.
    fn extend(&mut self, items: Vec<usize>) -> Read<()> {
        let top = self.top()?;
        match &mut self.nodes[top] {
            Node::List(all) | Node::Set(all) => all.extend(items),
            Node::Dict(all) => all.extend(pairs(&items)?),
            _ => return Err(Stop::NotYet("a pickle that adds items to an object".into())),
        }
        Ok(())
    }

    /// The few functions whose calls are only another way to write a value.
    fn called(&self, function: usize, arguments: usize) -> Read<Node<'d>> {
        let (Node::Global(module, name), Node::Tuple(arguments)) = (&self.nodes[function], &self.nodes[arguments])
        else {
            return Err(self.unsupported(b'R'));
        };
        let first = arguments.first().map(|&first| &self.nodes[first]);
        Ok(match (module.as_str(), name.as_str(), first) {
            ("builtins", "set", Some(Node::List(items))) => Node::Set(items.clone()),
            ("builtins", "frozenset", Some(Node::List(items))) => Node::Frozen(items.clone()),
            ("builtins", "bytes", None) => Node::Bytes(vec![]),
            ("builtins", "bytearray", None) => Node::ByteArray(vec![]),
            ("builtins", "bytearray", Some(Node::Bytes(all))) => Node::ByteArray(all.clone()),
            ("_codecs", "encode", Some(Node::Text(text))) => {
                let all = text.chars().map(|letter| u8::try_from(letter).ok()).collect::<Option<Vec<u8>>>();
                Node::Bytes(all.ok_or_else(|| self.unsupported(b'R'))?)
            }
            _ => return Err(Stop::NotYet(format!("a call of `{module}.{name}` in a pickle"))),
        })
    }
}

fn pairs(items: &[usize]) -> Read<Vec<(usize, usize)>> {
    let (pairs, rest) = items.as_chunks::<2>();
    match rest {
        [] => Ok(pairs.iter().map(|&[key, value]| (key, value)).collect()),
        _ => Err(Stop::Wrong("odd number of items for DICT".into())),
    }
}

/// An int from its bytes, of which the last one has the sign.
fn int_of(part: &[u8]) -> Node<'static> {
    let is_negative = part.last().is_some_and(|&byte| byte >= 0x80);
    let filler = if is_negative { 0xff } else { 0 };
    let limb = |chunk: &[u8]| {
        let mut all = [filler; 8];
        all[..chunk.len()].copy_from_slice(chunk);
        u64::from_le_bytes(all)
    };
    let mut limbs: Vec<u64> = part.chunks(8).map(limb).collect();
    let sign = if is_negative { u64::MAX } else { 0 };
    while limbs.len() > 1 && limbs[limbs.len() - 1] == sign && (limbs[limbs.len() - 2] >> 63 == 1) == is_negative {
        limbs.pop();
    }
    if let [] | [_] = limbs[..] {
        return Node::Int(limbs.first().map_or(0, |&limb| limb as i64));
    }
    if is_negative {
        let mut carry = true;
        for limb in &mut limbs {
            let (sum, is_over) = (!*limb).overflowing_add(carry.into());
            (*limb, carry) = (sum, is_over);
        }
        limbs.extend(carry.then_some(1));
    }
    while limbs.last() == Some(&0) {
        limbs.pop();
    }
    Node::Large(limbs, is_negative)
}

struct Maker<'n, 'd, 't> {
    nodes: &'n [Node<'d>],
    forms: Vec<Form<'t>>,
    /// The objects that somebody can change, by their node, with their shapes.
    made: BTreeMap<usize, (Ref, usize)>,
    /// Which nodes have which types.
    fits: BTreeMap<(usize, usize), bool>,
}

/// A value that still has to be made, with its type, its place and how deep it is.
type Open = (usize, usize, NewPlace, usize);

impl<'d> Maker<'_, 'd, '_> {
    /// Whether a node has a type. While one is being looked at, the answer for it is yes.
    fn has_type(&mut self, node: usize, form: usize, depth: usize) -> Read<bool> {
        if depth > DEEPEST {
            return Err(Stop::NotYet("a pickle that is nested so deeply".into()));
        }
        if let Some(&fits) = self.fits.get(&(node, form)) {
            return Ok(fits);
        }
        let parts = match (&self.nodes[node], &self.forms[form]) {
            (Node::None, Form::None)
            | (Node::Bool(_), Form::Bool)
            | (Node::Int(_) | Node::Large(..), Form::Int)
            | (Node::Float(_), Form::Float)
            | (Node::Text(_), Form::Text)
            | (Node::Bytes(_), Form::Bytes(_))
            | (Node::ByteArray(_), Form::ByteArray(_)) => return Ok(true),
            (_, Form::Union(members)) => {
                let members = members.clone();
                self.fits.insert((node, form), true);
                let mut fits = false;
                for member in members {
                    fits = fits || self.has_type(node, member, depth + 1)?;
                }
                self.fits.insert((node, form), fits);
                return Ok(fits);
            }
            (Node::List(items), &Form::List(_, item))
            | (Node::Tuple(items), &Form::Row(_, item))
            | (Node::Set(items), &Form::Set(_, item)) => items.iter().map(|&node| (node, item)).collect::<Vec<_>>(),
            (Node::Frozen(items), &Form::Frozen(_, _, set)) => {
                let Form::Set(_, item) = self.forms[set] else { unreachable!("the compiler wrote a set") };
                items.iter().map(|&node| (node, item)).collect()
            }
            (Node::Tuple(items), Form::Tuple(_, types)) if items.len() == types.len() => {
                items.iter().copied().zip(types.iter().copied()).collect()
            }
            (Node::Dict(items), &Form::Dict(_, key, value)) => {
                items.iter().flat_map(|&(k, v)| [(k, key), (v, value)]).collect()
            }
            // Whatever is wrong with its attributes is better said about the object.
            (&Node::Object(class, ..), Form::Object(_, classes)) => return Ok(self.class_of(class, classes).is_some()),
            _ => return Ok(false),
        };
        self.fits.insert((node, form), true);
        for (part, inside) in parts {
            if !self.has_type(part, inside, depth + 1)? {
                self.fits.insert((node, form), false);
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The class with the name that a pickle has, among those that can be there.
    fn class_of(&self, class: usize, classes: &[usize]) -> Option<usize> {
        let Node::Global(module, name) = &self.nodes[class] else { return None };
        let is_it = |&&form: &&usize| match &self.forms[form] {
            Form::Class(class) => class.module == module && class.name == name,
            _ => false,
        };
        classes.iter().find(is_it).copied()
    }

    /// Makes a value with everything in it.
    fn fill(&mut self, cx: &mut Context, node: usize, form: usize, place: NewPlace, depth: usize) -> Read<()> {
        if depth > DEEPEST {
            return Err(Stop::NotYet("a pickle that is nested so deeply".into()));
        }
        let mut open = vec![(node, form, place, depth)];
        while let Some(next) = open.pop() {
            self.value(cx, next, &mut open)?;
        }
        Ok(())
    }

    fn value(&mut self, cx: &mut Context, (node, form, place, depth): Open, open: &mut Vec<Open>) -> Read<()> {
        if let Form::Union(members) = &self.forms[form] {
            for member in members.clone() {
                if self.has_type(node, member, 0)? {
                    return self.value(cx, (node, member, place, depth), open);
                }
            }
            return Err(self.other(node, form));
        }
        let exact = match &self.forms[form] {
            Form::None => {
                return if let Node::None = self.nodes[node] { Ok(()) } else { Err(self.other(node, form)) };
            }
            Form::Int => Type::Int,
            Form::Float => Type::Float,
            Form::Bool => Type::Bool,
            Form::Text => Type::Text,
            &Form::Tuple(ty, _) => ty,
            &(Form::Bytes(shape) | Form::ByteArray(shape) | Form::List(shape, _) | Form::Row(shape, _)) => {
                Type::Ref(Shape(shape as u16))
            }
            &(Form::Dict(shape, ..) | Form::Set(shape, _) | Form::Frozen(shape, ..)) => Type::Ref(Shape(shape as u16)),
            Form::Object(_, classes) => {
                let &Node::Object(class, ..) = &self.nodes[node] else { return Err(self.other(node, form)) };
                let Some(class) = self.class_of(class, classes) else { return Err(self.other(node, form)) };
                return self.object(cx, (node, class, place, depth), form, open);
            }
            Form::Union(_) | Form::Class(_) | Form::Other => return Err(self.other(node, form)),
        };
        let place = enter(cx, place, exact);
        match (&self.nodes[node], &self.forms[form]) {
            (&Node::Bool(value), Form::Bool) => place.put_bool(value),
            (&Node::Float(value), Form::Float) => place.put_float(value),
            (&Node::Int(value), Form::Int) => {
                let word = word::new(cx, value);
                place.put_int(cx, word);
                word::drop(cx, word);
            }
            (Node::Large(limbs, is_negative), Form::Int) => {
                let word = word::from_limbs(cx, limbs, *is_negative);
                place.put_int(cx, word);
                word::drop(cx, word);
            }
            (Node::Tuple(items), Form::Tuple(ty, types)) if items.len() == types.len() => {
                let places = match *ty {
                    Type::Ref(shape) => {
                        let new = objects::new_empty(cx, shape.0 as usize);
                        put(cx, place, new);
                        new_places(cx, new)
                    }
                    _ => place.parts(cx),
                };
                let parts = items.iter().zip(types).zip(places);
                open.extend(parts.map(|((&node, &form), place)| (node, form, place, depth + 1)));
            }
            _ => {
                let new = self.shared(cx, (node, form), depth, open)?;
                put(cx, place, new);
            }
        }
        Ok(())
    }

    /// A value that is an object of its own. What is in a pickle once is only made once.
    fn shared(
        &mut self,
        cx: &mut Context,
        (node, form): (usize, usize),
        depth: usize,
        open: &mut Vec<Open>,
    ) -> Read<Ref> {
        let shape = match self.forms[form] {
            Form::Text => 0,
            Form::Bytes(shape) | Form::ByteArray(shape) | Form::List(shape, _) | Form::Row(shape, _) => shape,
            Form::Dict(shape, ..) | Form::Set(shape, _) | Form::Frozen(_, shape, _) => shape,
            _ => return Err(self.other(node, form)),
        };
        if let Some(&(known, of)) = self.made.get(&node) {
            if of != shape {
                return Err(Stop::NotYet(
                    "a pickle that has the same object in two places with different types".into(),
                ));
            }
            return Ok(known.keep());
        }
        let enough = |new: Option<Ref>| new.filter(|new| !new.is_none()).ok_or(Stop::Failure(Failure::OutOfMemory));
        let new = match (&self.nodes[node], &self.forms[form]) {
            (Node::Text(text), Form::Text) => text::new(cx, &[text]),
            (Node::Bytes(all), Form::Bytes(_)) | (Node::ByteArray(all), Form::ByteArray(_)) => {
                let write = |_: &mut Context, room: &mut Room| {
                    room.push(all);
                    true
                };
                enough(lists::fill(cx, shape, all.len(), write))?
            }
            (Node::List(items), &Form::List(_, item)) | (Node::Tuple(items), &Form::Row(_, item)) => {
                let new = enough(lists::with_length(cx, shape, items.len()).map(List::object))?;
                let places = new_places(cx, new);
                open.extend(items.iter().zip(places).map(|(&node, place)| (node, item, place, depth + 1)));
                new
            }
            (Node::Set(items), &Form::Set(_, item)) => {
                let items = items.clone();
                return self.set(cx, (node, shape, item), &items, depth);
            }
            (Node::Frozen(items), &Form::Frozen(_, _, set)) => {
                let Form::Set(inner, item) = self.forms[set] else { unreachable!("the compiler wrote a set") };
                let items = items.clone();
                let new = objects::new_empty(cx, shape);
                self.made.insert(node, (new, shape));
                let set = self.set(cx, (usize::MAX, inner, item), &items, depth)?;
                let inside = new_places(cx, new)[0];
                put(cx, inside, set);
                return Ok(new);
            }
            (Node::Dict(items), &Form::Dict(_, key, value)) => {
                let items = items.clone();
                let new = enough(Some(maps::new(cx, shape, items.len() as i64)))?;
                self.made.insert(node, (new, shape));
                let mut values = vec![];
                for (index, item) in items {
                    values.push((self.key(cx, new, (index, key), depth)?, item));
                }
                for (place, item) in values {
                    open.push((item, value, maps::blank_value(cx, new, place), depth + 1));
                }
                return Ok(new);
            }
            _ => return Err(self.other(node, form)),
        };
        self.made.insert(node, (new, shape));
        Ok(new)
    }

    fn set(
        &mut self,
        cx: &mut Context,
        (node, shape, item): (usize, usize, usize),
        items: &[usize],
        depth: usize,
    ) -> Read<Ref> {
        let new = maps::new(cx, shape, 0);
        if new.is_none() {
            return Err(Stop::Failure(Failure::OutOfMemory));
        }
        if node != usize::MAX {
            self.made.insert(node, (new, shape));
        }
        for &index in items {
            self.key(cx, new, (index, item), depth)?;
        }
        Ok(new)
    }

    /// Adds a key with everything in it. Returns the place of its entry.
    fn key(&mut self, cx: &mut Context, map: Ref, (node, form): (usize, usize), depth: usize) -> Read<usize> {
        let (apart, place) = maps::blank_key(cx, map.shape_number());
        let result = self.fill(cx, node, form, place, depth + 1);
        let place = maps::place_made(cx, map, apart);
        result?;
        place.map_err(Stop::Failure)
    }

    /// An object of a class, without calling anything of that class.
    fn object(
        &mut self,
        cx: &mut Context,
        (node, class, place, depth): Open,
        form: usize,
        open: &mut Vec<Open>,
    ) -> Read<()> {
        let &Node::Object(_, arguments, state) = &self.nodes[node] else { unreachable!("the caller looked") };
        let (Form::Class(class), Form::Object(exact, _)) = (&self.forms[class], &self.forms[form]) else {
            unreachable!("the compiler wrote a class")
        };
        let place = enter(cx, place, *exact);
        if let Some(&(known, _)) = self.made.get(&node) {
            put(cx, place, known.keep());
            return Ok(());
        }
        let name = class.name;
        let Node::Tuple(arguments) = &self.nodes[arguments] else { return Err(self.other(node, form)) };
        let values: Vec<usize> = if class.is_tuple {
            arguments.clone()
        } else {
            let items = match state.map(|state| &self.nodes[state]) {
                None => &[][..],
                Some(Node::Dict(items)) if arguments.is_empty() => items,
                Some(_) => return Err(Stop::NotYet(format!("the way in which a pickle has a `{name}`"))),
            };
            let find = |field: &str| {
                let is_it = |&&(key, _): &&(usize, usize)| match &self.nodes[key] {
                    Node::Text(text) => *text == field,
                    _ => false,
                };
                items.iter().rfind(is_it).map(|item| item.1)
            };
            if let Some(field) = class.fields.iter().find(|field| find(field.0).is_none()) {
                return Err(Stop::NotYet(format!("a pickle that has no `{}` for a `{name}`", field.0)));
            }
            if items.len() > class.fields.len() {
                return Err(Stop::NotYet(format!("a pickle with more attributes than a `{name}` has")));
            }
            class.fields.iter().filter_map(|field| find(field.0)).collect()
        };
        if values.len() != class.fields.len() {
            return Err(Stop::NotYet(format!("a pickle with another number of values than a `{name}` has")));
        }
        let places = match place.ty() {
            Type::Ref(_) => {
                let new = objects::new_empty(cx, class.shape);
                cx.note_made(new);
                put(cx, place, new);
                self.made.insert(node, (new, class.shape));
                new_places(cx, new)
            }
            _ => place.parts(cx),
        };
        let parts = values.into_iter().zip(&class.fields).zip(places);
        open.extend(parts.map(|((node, field), place)| (node, field.1, place, depth + 1)));
        Ok(())
    }

    #[cold]
    fn other(&self, node: usize, form: usize) -> Stop {
        let found = match &self.nodes[node] {
            Node::None => "`None`".into(),
            Node::Bool(_) => "a bool".into(),
            Node::Int(_) | Node::Large(..) => "an int".into(),
            Node::Float(_) => "a float".into(),
            Node::Text(_) => "a text".into(),
            Node::Bytes(_) => "a `bytes`".into(),
            Node::ByteArray(_) => "a `bytearray`".into(),
            Node::List(_) => "a list".into(),
            Node::Tuple(_) => "a tuple".into(),
            Node::Dict(_) => "a dictionary".into(),
            Node::Set(_) => "a set".into(),
            Node::Frozen(_) => "a `frozenset`".into(),
            Node::Global(module, name) => format!("`{module}.{name}`"),
            &Node::Object(class, ..) => match &self.nodes[class] {
                Node::Global(module, name) => format!("a `{module}.{name}`"),
                _ => "an object".into(),
            },
        };
        Stop::NotYet(format!("the pickle has {found} where its type has {}", self.name(form, 0)))
    }

    /// How a type is written, up to some depth.
    fn name(&self, form: usize, depth: usize) -> String {
        if depth > 3 {
            return "...".into();
        }
        let name = |form: usize| self.name(form, depth + 1);
        let all =
            |forms: &[usize], between: &str| forms.iter().map(|&form| name(form)).collect::<Vec<_>>().join(between);
        let text = match &self.forms[form] {
            Form::None => "None".into(),
            Form::Int => "int".into(),
            Form::Float => "float".into(),
            Form::Bool => "bool".into(),
            Form::Text => "str".into(),
            Form::Bytes(_) => "bytes".into(),
            Form::ByteArray(_) => "bytearray".into(),
            &Form::List(_, item) => format!("list[{}]", name(item)),
            &Form::Row(_, item) => format!("tuple[{}, ...]", name(item)),
            Form::Tuple(_, items) => format!("tuple[{}]", all(items, ", ")),
            &Form::Dict(_, key, value) => format!("dict[{}, {}]", name(key), name(value)),
            &Form::Set(_, item) => format!("set[{}]", name(item)),
            &Form::Frozen(_, _, set) => format!("frozen{}", name(set)),
            Form::Union(items) | Form::Object(_, items) => all(items, " | "),
            Form::Class(class) => class.name.into(),
            Form::Other => "something else".into(),
        };
        if depth == 0 { format!("`{text}`") } else { text }
    }
}

/// Moves an object to its place.
fn put(cx: &mut Context, place: NewPlace, object: Ref) {
    assert!(place.put_object(cx, object), "it was made for this type");
}
