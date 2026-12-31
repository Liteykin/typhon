//! Text: letters, methods, f-strings, and turning values into text.

use crate::Constant;
use crate::build::{Builder, Mutations, What};
use crate::lists::Source;
use typhon_check::{Amount, Format, Gives, Place, Special, Takes, TextMethod, Ty};
use typhon_ir::{format, reading, *};
use typhon_syntax::{Arg, BinaryOp, Builtin, CompareOp, Conversion, Expr, ExprId, List as Range};

/// A piece of something that is written.
pub enum Piece {
    Text(String),
    /// A text that certainly isn't `None`.
    Same(Val),
    /// A value, as `str` shows it.
    Value(Val),
    /// The same with quotes around text, and whether only ASCII is allowed.
    Quoted(Val, bool),
    /// A text with numbers instead of all characters outside of ASCII.
    Escaped(Val),
    /// An object whose class says how to show it.
    Own(Own),
    /// A value of a union.
    AnyOf(Own),
    /// With a format, whose width and precision come after it.
    Formatted(Val, Format, [Val; 2]),
}

use crate::special::Own;

impl Builder<'_, '_, '_> {
    pub fn is_text(&self, v: Val) -> bool {
        self.f.ty(v) == Type::Text
    }

    pub fn literal_text(&mut self, text: impl Into<String>) -> Val {
        let text = self.text(text.into());
        self.emit(Op::Text(text), Type::Text)
    }

    /// The path, the line and the function of the call that is being made, whether somebody uses
    /// what it returns, and the module.
    pub fn place_of_call(&mut self) -> Val {
        if self.program.is_of_library(self.scope.function) {
            return self.literal_text("");
        }
        let (file, line) = self.program.tree.line_of(self.place.span.lo);
        let function = self.program.name(self.f.frames[self.place.frame as usize].function);
        let is_used = self.unused.is_none_or(|unused| unused.hi != self.place.span.hi);
        let (path, module) = (&file.path, &file.module);
        self.literal_text(format!("{path}\0{line}\0{function}\0{}\0{module}", is_used as u8))
    }

    pub fn call_routine(&mut self, routine: Routine, args: &[Val], ty: Type) -> Val {
        let args = self.list(args);
        self.emit(Op::Runtime(routine, args), ty)
    }

    /// `None` as a value of its own.
    pub fn nothing(&mut self) -> Val {
        self.emit(Op::Null, Type::Text)
    }

    /// The text that is written out in the code, if this is one.
    fn known_text(&self, v: Val) -> Option<&str> {
        if let Op::Text(text) = self.f.op(v) { Some(&self.f.texts[text as usize]) } else { None }
    }

    /// The number of a character, if a text certainly is only that. Then nobody has to make
    /// a text to compare it.
    fn code_of(&mut self, v: Val) -> Option<Val> {
        if let Op::Runtime(Routine::Letter, args) = self.f.op(v) {
            return Some(self.f.list(args)[0]);
        }
        let mut letters = self.known_text(v)?.chars();
        let (code, rest) = (letters.next()? as i64, letters.next());
        rest.is_none().then(|| self.int(code))
    }

    /// The character with a number, if there is one. Half of a pair in UTF-16 isn't possible.
    fn letter_of(&mut self, code: Val) -> Val {
        for (order, bound) in [(Order::Ge, 0), (Order::Le, char::MAX as i64)] {
            let bound = self.int(bound);
            let holds = self.compare_ints(order, code, bound);
            self.check(holds, Failure::CharacterRange);
        }
        let tests = [(Order::Lt, 0xD800), (Order::Gt, 0xDFFF)].map(|(order, bound)| {
            let bound = self.int(bound);
            self.compare_ints(order, code, bound)
        });
        let is_whole = self.combine(Binary::Or, &tests);
        self.check(is_whole, Failure::HalfCharacter);
        self.call_routine(Routine::Letter, &[code], Type::Text)
    }

    /// The character at a place that is known to be there.
    pub fn letter(&mut self, text: Val, place: Val) -> Val {
        let code = self.call_routine(Routine::TextCode, &[text, place], Type::Int);
        self.call_routine(Routine::Letter, &[code], Type::Text)
    }

    pub fn compare_texts(&mut self, op: CompareOp, left: Val, right: Val) -> Val {
        let order = match op {
            CompareOp::Eq => Order::Eq,
            CompareOp::Ne => Order::Ne,
            CompareOp::Lt => Order::Lt,
            CompareOp::Le => Order::Le,
            CompareOp::Gt => Order::Gt,
            CompareOp::Ge => Order::Ge,
            _ => unreachable!("handled by the caller"),
        };
        if let (Some(a), Some(b)) = (self.code_of(left), self.code_of(right)) {
            return self.compare_ints(order, a, b);
        }
        if matches!(op, CompareOp::Eq | CompareOp::Ne) {
            let equal = self.call_routine(Routine::TextEqual, &[left, right], Type::Int);
            return self.answer(equal, op == CompareOp::Eq);
        }
        let found = self.call_routine(Routine::TextCompare, &[left, right], Type::Int);
        let zero = self.int(0);
        self.compare_ints(order, found, zero)
    }

    /// `part in text`
    pub fn text_contains(&mut self, part: Val, text: Val, is: bool) -> Val {
        const MOST: usize = 16;
        if let Some(all) = self.known_text(text).filter(|all| (1..=MOST).contains(&all.chars().count()))
            && matches!(self.f.op(part), Op::Runtime(Routine::Letter, _))
        {
            let all: Vec<char> = all.chars().collect();
            let code = self.code_of(part).expect("it is a letter");
            let tests: Vec<Val> = all
                .into_iter()
                .map(|letter| {
                    let letter = self.int(letter as i64);
                    self.compare_ints(Order::Eq, code, letter)
                })
                .collect();
            let found = self.combine(Binary::Or, &tests);
            return if is { found } else { self.not(found) };
        }
        let found = self.call_routine(Routine::TextHas, &[text, part], Type::Int);
        self.answer(found, is)
    }

    pub fn text_operator(&mut self, op: BinaryOp, left: Val, right: Val) -> Val {
        if op == BinaryOp::Add {
            if let (Some(a), Some(b)) = (self.known_text(left), self.known_text(right)) {
                let both = format!("{a}{b}");
                return self.literal_text(both);
            }
            if let Op::Runtime(Routine::Letter, args) = self.f.op(right) {
                let code = self.f.list(args)[0];
                return self.call_routine(Routine::TextPush, &[left, code], Type::Text);
            }
            return self.call_routine(Routine::TextAdd, &[left, right], Type::Text);
        }
        let (text, count) = if self.is_text(left) { (left, right) } else { (right, left) };
        let count = self.widen(count);
        self.call_routine(Routine::TextRepeat, &[text, count], Type::Text)
    }

    /// Whether code runs nothing that could change an object, apart from the numbers and
    /// texts that it computes. `from` is where a statement starts.
    pub fn is_quiet(&self, id: ExprId) -> bool {
        let tree = self.program.tree;
        let checked = self.program.checked;
        let all = |items: Range| tree.items[items.range()].iter().all(|&id| self.is_quiet(id));
        // An operator on an object can call a method.
        let plain = |id: ExprId| self.is_quiet(id) && checked.known.class_number(checked.ty(id)).is_none();
        // And so can comparing or showing whatever contains one.
        let bare =
            |id: ExprId| plain(id) && Hook::ALL.iter().all(|&hook| !self.program.can_ask(hook, self.program.ty(id)));
        match tree[id] {
            Expr::Int(_) | Expr::HugeInt(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Name(_) => true,
            Expr::NoneValue | Expr::IsMain | Expr::Place => true,
            Expr::Unary(_, a) => plain(a),
            Expr::Compare(CompareOp::Is | CompareOp::IsNot, a, b) => self.is_quiet(a) && self.is_quiet(b),
            Expr::Binary(_, a, b) => plain(a) && plain(b),
            Expr::Compare(_, a, b) => bare(a) && bare(b),
            Expr::And(items) | Expr::Or(items) => tree.items[items.range()].iter().all(|&id| plain(id)),
            Expr::Join(items) | Expr::Fill { items, .. } | Expr::Tuple(items) | Expr::Slice(items) => all(items),
            Expr::Operand { of, .. } => self.is_quiet(of),
            Expr::IfElse { test, then, other } => plain(test) && self.is_quiet(then) && self.is_quiet(other),
            Expr::Attribute { object, name } => {
                let class = checked.known.class(checked.ty(object));
                self.is_quiet(object) && class.is_none_or(|class| class.method(name).is_none())
            }
            Expr::Item { object, index } => plain(object) && self.is_quiet(index),
            Expr::Show { value, .. } => bare(value),
            Expr::Method { args, .. } => {
                let args = &tree.args[args.range()];
                self.program.checked.ty(args[0].value) == Ty::Str && args.iter().all(|a| self.is_quiet(a.value))
            }
            Expr::Call { callee, args } => {
                callee.builtin().is_some_and(|b| b != Builtin::Print && b != Builtin::Input)
                    && tree.args[args.range()].iter().all(|a| bare(a.value))
            }
            _ => false,
        }
    }

    pub fn text_method(&mut self, id: ExprId, name: &str, text: Val, args: &[Arg]) -> Val {
        use Routine::*;
        let tree = self.program.tree;
        let method = TextMethod::named(name).expect("the checker knows this method");
        let given = method.arrange(args, |arg| arg.name.map_or(String::new(), |n| tree.name(n).to_string()));
        if let ("join", &[Some(items)]) = (name, &given[..])
            && self.gives_texts(items)
        {
            return self.join_each(None, text, items);
        }
        // They are computed in the order in which they are written.
        let mut values = vec![None; given.len()];
        for arg in args {
            let place = given.iter().position(|&g| g == Some(arg.value)).expect("each argument has its place");
            values[place] = Some(self.text_argument(method.takes[place].1, arg.value));
        }
        let mut list = vec![text];
        for (value, &(_, takes)) in values.into_iter().zip(method.takes) {
            let value = value.unwrap_or_else(|| self.missing(takes));
            list.push(value);
        }
        if let Some(test) = test_named(name) {
            return self.test_text(name, test, text);
        }
        let mut number = |n: i64| {
            let number = self.int(n);
            list.push(number);
        };
        let routine = match name {
            "title" => TextTitle,
            "capitalize" => TextCapitalize,
            "swapcase" => TextSwap,
            "casefold" => TextFold,
            "rjust" => (number(1), TextPad).1,
            "ljust" => (number(2), TextPad).1,
            "center" => (number(3), TextPad).1,
            "lstrip" => (number(1), TextStrip).1,
            "rstrip" => (number(2), TextStrip).1,
            "strip" => (number(3), TextStrip).1,
            "partition" => (number(0), TextPartition).1,
            "rpartition" => (number(1), TextPartition).1,
            "count" => TextCount,
            "find" | "index" => TextFind,
            "rfind" | "rindex" => TextFindLast,
            "startswith" => TextStarts,
            "endswith" => TextEnds,
            "expandtabs" => TextTabs,
            "join" => TextJoin,
            "lower" => TextLower,
            "upper" => TextUpper,
            "removeprefix" => TextWithoutStart,
            "removesuffix" => TextWithoutEnd,
            "replace" => TextReplace,
            "zfill" => TextZeros,
            "split" => TextSplit,
            "rsplit" => TextSplitLast,
            "splitlines" => TextLines,
            _ => unreachable!("the checker rejects `{name}`"),
        };
        match routine {
            TextSplit | TextSplitLast | TextPartition => {
                let separator = given[0].filter(|&id| !matches!(tree[id], Expr::NoneValue));
                separator.into_iter().for_each(|id| self.check_separator(id, list[1]));
            }
            TextPad => self.check_fill(list[2]),
            _ => {}
        }
        let ty = self.program.ty(id);
        match method.gives {
            Gives::Texts => {
                let Type::Ref(shape) = ty else { unreachable!("a list is an object") };
                let shape = self.int(shape.0.into());
                list.push(shape);
                self.call_routine(routine, &list, ty)
            }
            Gives::Three => {
                let first = self.call_routine(routine, &list, Type::Text);
                let [middle, last] = [0, 1].map(|part| self.emit(Op::Extra(part), Type::Text));
                self.tuple(ty, &[first, middle, last])
            }
            // One of several texts is enough.
            Gives::Bool => {
                let parts = match self.tuple_parts(self.f.ty(list[1])) {
                    Some(parts) => (0..parts.len() as u32).map(|index| self.field(list[1], index)).collect(),
                    None => vec![list[1]],
                };
                let tests: Vec<Val> = parts
                    .into_iter()
                    .map(|part| {
                        let found = self.call_routine(routine, &[list[0], part, list[2], list[3]], Type::Int);
                        self.answer(found, true)
                    })
                    .collect();
                self.combine(Binary::Or, &tests)
            }
            Gives::Int => {
                let found = self.call_routine(routine, &list, Type::Int);
                if name.ends_with("index") {
                    let zero = self.int(0);
                    let holds = self.compare_ints(Order::Ge, found, zero);
                    self.check(holds, Failure::PartNotFound);
                }
                found
            }
            Gives::Text => self.call_routine(routine, &list, Type::Text),
        }
    }

    /// Whether this is a list comprehension, and all items are texts.
    fn gives_texts(&self, items: ExprId) -> bool {
        matches!(self.program.tree[items], Expr::Comprehension { gives: typhon_syntax::Gives::List, .. })
            && self.item_of(items) == Type::Text
    }

    /// The parts of `between.join([…])`, if [`Self::join_each`] can do that.
    pub fn joined(&self, id: ExprId) -> Option<(ExprId, ExprId)> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let Expr::Method { name, args } = tree[id] else { return None };
        let [between, items] = &tree.args[args.range()] else { return None };
        let is_plain = tree.symbols.name(name) == "join" && checked.ty(between.value) == Ty::Str;
        (is_plain && self.gives_texts(items.value)).then_some((between.value, items.value))
    }

    /// `between.join([…])`: each text is added to the result right away, or to the text on the
    /// left of a `+`. Nobody can tell whether there ever was a list.
    pub fn join_each(&mut self, left: Option<Val>, between: Val, items: ExprId) -> Val {
        let is_empty = self.known_text(between).is_some_and(str::is_empty);
        let (source, changes) = (Source::Each(items), Mutations::default());
        let left = left.unwrap_or_else(|| self.literal_text(""));
        if is_empty {
            return self.go_over(&source, &[left], &changes, &mut |b, item, _, state| {
                vec![b.text_operator(BinaryOp::Add, state[0], item)]
            })[0];
        }
        let is_first = self.constant(Constant::Bool(true));
        self.go_over(&source, &[left, is_first], &changes, &mut |b, item, _, state| {
            let is_later = b.constant(Constant::Bool(false));
            let (later, after) = (b.new_block(), b.new_block());
            let args = b.list(&[state[0]]);
            b.end(End::Branch(state[1], Target { block: after, args }, b.target(later)));
            b.start(later);
            let longer = b.text_operator(BinaryOp::Add, state[0], between);
            let args = b.list(&[longer]);
            b.end(End::Jump(Target { block: after, args }));
            b.start(after);
            let all = b.param(Type::Text);
            vec![b.text_operator(BinaryOp::Add, all, item), is_later]
        })[0]
    }

    /// There has to be something to split at.
    fn check_separator(&mut self, id: ExprId, separator: Val) {
        let checked = self.program.checked;
        let after = matches!(checked.ty(id), Ty::Maybe(_)).then(|| {
            let (there, after) = (self.new_block(), self.new_block());
            let is_none = self.is_none(separator, true);
            self.end(End::Branch(is_none, self.target(after), self.target(there)));
            self.start(there);
            after
        });
        let has_letters = self.has_letters(separator);
        self.check(has_letters, Failure::EmptySeparator);
        if let Some(after) = after {
            self.end(End::Jump(self.target(after)));
            self.start(after);
        }
    }

    fn check_fill(&mut self, fill: Val) {
        let (length, one) = (self.text_length(fill), self.int(1));
        let holds = self.compare_ints(Order::Eq, length, one);
        self.check(holds, Failure::NotOneFill);
    }

    /// `ord(text)`
    fn number_of_letter(&mut self, text: Val) -> Val {
        let length = self.text_length(text);
        match self.known_int(length) {
            Some(1) => self.works(Failure::NotACharacter),
            Some(_) => _ = self.routine(Routine::NotOneLetter, &[length], Type::Nothing),
            None => {
                let one = self.int(1);
                let is_other = self.compare_ints(Order::Ne, length, one);
                let (other, go_on) = (self.new_block(), self.new_block());
                self.end(End::Branch(is_other, self.target(other), self.target(go_on)));
                self.start(other);
                if !self.is_handled_quietly("TypeError") {
                    self.routine(Routine::NotOneLetter, &[length], Type::Nothing);
                    self.end(End::Never);
                }
                self.start(go_on);
            }
        }
        self.code_of(text).unwrap_or_else(|| {
            let first = self.int(0);
            self.routine(Routine::TextCode, &[text, first], Type::Int)
        })
    }

    fn text_argument(&mut self, takes: Takes, id: ExprId) -> Val {
        match takes {
            Takes::Texts => {
                let checked = self.program.checked;
                let list = self.program.machine(checked.known.list_with(Ty::Str));
                match checked.plain_items.get(&id) {
                    Some(&function) => self.values_of_members(id, list, function),
                    None => self.as_items(id, list),
                }
            }
            Takes::MaybeText => {
                let value = self.value_or_nothing(id);
                self.or_none(value)
            }
            Takes::Place(_) => match self.value_or_nothing(id) {
                Some(value) => self.widen(value),
                None => self.missing(takes),
            },
            Takes::Int | Takes::IntOr(_) => {
                let value = self.value(id);
                self.widen(value)
            }
            Takes::Flag => {
                let test = self.truth(id);
                self.widen(test)
            }
            Takes::Text | Takes::Any | Takes::Fill => self.value(id),
        }
    }

    /// What an argument is when it is left out.
    fn missing(&mut self, takes: Takes) -> Val {
        match takes {
            Takes::Fill => self.literal_text(" "),
            Takes::MaybeText => self.nothing(),
            Takes::IntOr(default) | Takes::Place(default) => self.int(default),
            Takes::Flag => self.int(0),
            _ => unreachable!("the checker wants this argument"),
        }
    }

    /// `text.isdigit()` and the like. A single letter in ASCII only takes a few comparisons.
    fn test_text(&mut self, name: &str, test: Routine, text: Val) -> Val {
        let slow = |b: &mut Self| {
            let found = b.call_routine(test, &[text], Type::Int);
            b.answer(found, true)
        };
        let (lower, upper, digit) = (('a', 'z'), ('A', 'Z'), ('0', '9'));
        let ranges: &[(char, char)] = match name {
            "isalnum" => &[lower, upper, digit],
            "isalpha" => &[lower, upper],
            "isdecimal" | "isdigit" | "isnumeric" => &[digit],
            "islower" => &[lower],
            "isupper" | "istitle" => &[upper],
            "isspace" => &[('\t', '\r'), ('\x1c', ' ')],
            _ => return slow(self),
        };
        let Op::Runtime(Routine::Letter, args) = self.f.op(text) else { return slow(self) };
        let code = self.f.list(args)[0];
        let end = self.int(128);
        let is_ascii = self.compare_ints(Order::Lt, code, end);
        let (ascii, other) = (self.new_block(), self.new_block());
        self.end(End::Branch(is_ascii, self.target(ascii), self.target(other)));
        self.start(ascii);
        let tests: Vec<Val> = ranges
            .iter()
            .map(|&(first, last)| {
                let (first, last) = (self.int(first as i64), self.int(last as i64));
                let tests = [self.compare_ints(Order::Ge, code, first), self.compare_ints(Order::Le, code, last)];
                self.combine(Binary::And, &tests)
            })
            .collect();
        let fast = self.combine(Binary::Or, &tests);
        let fast = (self.block, fast);
        self.start(other);
        let slow = slow(self);
        let slow = (self.block, slow);
        self.meet_with_value(&[fast, slow])
    }

    /// Functions that are about text.
    pub fn text_builtin(&mut self, call: ExprId, builtin: Builtin, args: &[Arg]) -> Val {
        let Some(id) = args.first().map(|a| a.value) else {
            return match builtin {
                Builtin::Input => {
                    let nothing = self.nothing();
                    self.call_routine(Routine::TextInput, &[nothing], Type::Text)
                }
                _ => self.literal_text(""),
            };
        };
        let ty = self.program.checked.ty(id);
        let Some(value) = self.value_or_nothing(id) else {
            let none = self.literal_text("None");
            return match builtin {
                Builtin::Input => self.call_routine(Routine::TextInput, &[none], Type::Text),
                _ => none,
            };
        };
        match builtin {
            Builtin::Str => {
                let piece = self.piece(value, ty, false);
                self.text_of(vec![piece])
            }
            Builtin::Repr => {
                let piece = self.piece(value, ty, true);
                self.text_of(vec![piece])
            }
            Builtin::Ascii => {
                let shown = self.in_ascii(value, ty);
                self.text_of(vec![shown])
            }
            Builtin::Input => {
                let prompt = {
                    let piece = self.piece(value, ty, false);
                    self.text_of(vec![piece])
                };
                let line = self.call_routine(Routine::TextInput, &[prompt], Type::Text);
                self.printed();
                line
            }
            Builtin::Ord => self.number_of_letter(value),
            Builtin::Chr => {
                let code = self.widen(value);
                match self.known_int(code).and_then(|code| char::from_u32(code.try_into().ok()?)) {
                    Some(letter) => self.literal_text(letter),
                    None => self.letter_of(code),
                }
            }
            Builtin::Hex | Builtin::Oct | Builtin::Bin => {
                let kind = match builtin {
                    Builtin::Hex => b'x',
                    Builtin::Oct => b'o',
                    _ => b'b',
                };
                let format = Format { alternate: true, kind, ..Format::PLAIN };
                let none = self.int(-1);
                self.text_of(vec![Piece::Formatted(value, format, [none; 2])])
            }
            Builtin::Format => {
                if let Some(special) = self.program.checked.special(Place::Whole(call)) {
                    return self.own_format(special, value, args.get(1).map(|format| format.value));
                }
                let piece = match args.get(1) {
                    Some(format) => self.formatted(value, ty, format.value),
                    None => self.piece(value, ty, false),
                };
                self.text_of(vec![piece])
            }
            _ => unreachable!("handled by the caller"),
        }
    }

    /// `int(text, base)` and `float(text)`
    pub fn number_of_text(&mut self, builtin: Builtin, text: Val, base: Option<Val>) -> Val {
        let base = base.unwrap_or_else(|| self.int(10));
        let base = self.widen(base);
        // `float("inf")` is how Python writes that number.
        let known = self.known_text(text).filter(|text| text.is_ascii());
        if builtin == Builtin::Float {
            if let Some(value) = known.and_then(reading::float) {
                self.works(Failure::NotAFloat);
                return self.constant(Constant::Float(value));
            }
            let is_unseen = self.fails_unseen("ValueError");
            return self.call_routine(Routine::TextToFloat, &[text, is_unseen], Type::Float);
        }
        if let (Some(known), Some(base @ (0 | 2..=36))) = (known, self.known_int(base))
            && let Some((is_negative, digits, base)) = reading::digits(known, base)
            && let Some(value) = whole(is_negative, &digits, base)
        {
            self.works(Failure::NotANumber);
            return self.int(value);
        }
        let is_unseen = self.fails_unseen("ValueError");
        self.call_routine(Routine::TextToInt, &[text, base, is_unseen], Type::Int)
    }

    /// The pieces of an f-string. All of its values are computed here, and nothing is
    /// written yet. `is_last` says that nothing is computed after it.
    pub fn pieces(&mut self, items: Range, is_last: bool, all: &mut Vec<Piece>) {
        let tree = self.program.tree;
        let items = &tree.items[items.range()];
        for (index, &item) in items.iter().enumerate() {
            let piece = match tree[item] {
                Expr::Str(text) => Piece::Text(tree.texts[text as usize].to_string()),
                Expr::Show { value, how, format } => {
                    let ty = self.program.checked.ty(value);
                    let piece = self.at(tree.span(value), |b| match b.program.checked.special(Place::Whole(item)) {
                        Some(special) => {
                            let object = b.value(value);
                            Piece::Same(b.own_format(special, object, format))
                        }
                        None => b.shown(value, ty, how, format),
                    });
                    // A method can write something too, and that comes before the text.
                    let asks = matches!(piece, Piece::Own(_) | Piece::AnyOf(_))
                        || self.program.can_ask(Hook::Show, self.program.machine(Some(ty)));
                    let can_change = asks
                        || self.is_mutable(ty) && !(is_last && items[index + 1..].iter().all(|&i| self.is_quiet(i)));
                    match can_change {
                        // Later values could change what this one looks like.
                        true => Piece::Same(self.text_of(vec![piece])),
                        false => piece,
                    }
                }
                // A function of the library writes what has an open format.
                _ => Piece::Same(self.value(item)),
            };
            all.push(piece);
        }
    }

    /// The pieces of a format that is filled with values, which are computed first.
    pub fn filled(&mut self, items: Range, values: u32, is_last: bool, all: &mut Vec<Piece>) -> Vec<Val> {
        let tree = self.program.tree;
        let before = self.wholes.len();
        for &value in &tree.items[items.range()][..values as usize] {
            if let Expr::Str(_) = tree[value] {
                continue;
            }
            let computed = self.value_or_nothing(value);
            self.wholes.push((value, computed));
        }
        self.pieces(Range { start: items.start + values, len: items.len - values }, is_last, all);
        self.wholes.drain(before..).filter_map(|(_, value)| value).collect()
    }

    /// Whether what a value looks like can change.
    pub(crate) fn is_mutable(&self, ty: Ty) -> bool {
        let known = &self.program.checked.known;
        let (mut open, mut unions) = (vec![ty], vec![]);
        while let Some(ty) = open.pop() {
            match known.sure(ty) {
                Ty::List(_) | Ty::Dict(_) | Ty::Set(_) | Ty::Class(_) => return true,
                ty @ Ty::Union(_) => known.open_union(ty, &mut unions, &mut open),
                ty => open.extend(known.parts(ty).unwrap_or_default()),
            }
        }
        false
    }

    fn shown(&mut self, id: ExprId, ty: Ty, how: Conversion, format: Option<ExprId>) -> Piece {
        let Some(value) = self.value_or_nothing(id) else {
            let none = Piece::Text("None".into());
            return match format {
                Some(format) => {
                    let none = self.text_of(vec![none]);
                    self.formatted(none, Ty::Str, format)
                }
                None => none,
            };
        };
        let (value, ty) = match how {
            Conversion::Whole if ty == Ty::Float => {
                (self.emit(Op::Unary(Unary::CheckedTruncate, value), Type::Int), Ty::Int)
            }
            Conversion::Whole => (self.widen(value), Ty::Int),
            _ => (value, ty),
        };
        let how = match ty {
            Ty::Class(class)
                if how == Conversion::None && self.program.tree.classes[class as usize].is_shown_first() =>
            {
                Conversion::Str
            }
            _ => how,
        };
        let piece = match how {
            Conversion::Repr => self.piece(value, ty, true),
            Conversion::Ascii => self.in_ascii(value, ty),
            Conversion::Str | Conversion::None | Conversion::Whole | Conversion::Number => self.piece(value, ty, false),
        };
        match format {
            None => piece,
            Some(format) if matches!(how, Conversion::None | Conversion::Whole | Conversion::Number) => {
                self.formatted(value, ty, format)
            }
            Some(format) => {
                let text = self.text_of(vec![piece]);
                self.formatted(text, Ty::Str, format)
            }
        }
    }

    /// What an object says itself that it looks like.
    fn own_format(&mut self, special: Special, object: Val, format: Option<ExprId>) -> Val {
        let format = match format {
            Some(format) => self.value(format),
            None => self.literal_text(""),
        };
        self.ask(special.class, special.name, object, &[format])
    }

    fn formatted(&mut self, value: Val, ty: Ty, format: ExprId) -> Piece {
        let read = Format::read(self.program.tree, format).expect("the checker read this format too");
        let is_union = self.is_union(value);
        let format = match is_union {
            true => read,
            false => read.and_then(|format| format.of(ty).ok()),
        };
        let Some(format) = format else { return self.piece(value, ty, false) };
        let amounts = [format.width, format.precision].map(|amount| match amount {
            Amount::None => self.int(-1),
            Amount::Known(amount) => self.int(amount.into()),
            Amount::Value(id) => {
                let amount = self.value(id);
                let (amount, zero) = (self.widen(amount), self.int(0));
                let holds = self.compare_ints(Order::Ge, amount, zero);
                self.check(holds, Failure::AmountBelowZero);
                amount
            }
        });
        if !is_union {
            let value = if format.is_float(ty) { self.float(value) } else { self.widen(value) };
            return Piece::Formatted(value, format, amounts);
        }
        // Each type has its own rules for the same format.
        Piece::Same(self.value_by_type(value, ty, &mut |b, found| {
            let (value, ty) = found.expect("the checker made sure of it");
            let format = format.of(ty).expect("the checker tried it");
            let value = if format.is_float(ty) { b.float(value) } else { b.widen(value) };
            b.text_of(vec![Piece::Formatted(value, format, amounts)])
        }))
    }

    /// One text of several pieces.
    pub fn text_of(&mut self, pieces: Vec<Piece>) -> Val {
        match pieces[..] {
            [Piece::Same(value)] => return value,
            [Piece::Own(own)] => return self.own_text(own),
            [Piece::AnyOf(Own { value, ty, is_repr })] => {
                return self.value_by_type(value, ty, &mut |b, found| match found {
                    Some((value, ty)) => {
                        let piece = b.piece(value, ty, is_repr);
                        b.text_of(vec![piece])
                    }
                    None => b.literal_text("None"),
                });
            }
            [Piece::Value(value)] if self.f.ty(value) == Type::Bool => {
                let (yes, no) = (self.literal_text("True"), self.literal_text("False"));
                return self.emit(Op::Select(value, yes, no), Type::Text);
            }
            _ => {}
        }
        if pieces.iter().all(|piece| matches!(piece, Piece::Text(_))) {
            let all: String =
                pieces.iter().map(|piece| if let Piece::Text(text) = piece { &**text } else { "" }).collect();
            return self.literal_text(all);
        }
        // A method for the text of an object can make other texts, so those come first.
        let pieces = pieces.into_iter().map(|piece| match piece {
            Piece::Own(own) => Piece::Same(self.own_text(own)),
            piece => piece,
        });
        let pieces = pieces.collect();
        self.call_routine(Routine::TextStart, &[], Type::Nothing);
        self.write(pieces);
        self.call_routine(Routine::TextEnd, &[], Type::Text)
    }

    /// What `ascii` makes of a value.
    fn in_ascii(&mut self, value: Val, ty: Ty) -> Piece {
        if let own @ (Piece::Own(_) | Piece::AnyOf(_)) = self.piece(value, ty, true) {
            return Piece::Escaped(self.text_of(vec![own]));
        }
        if self.is_text(value) || !self.f.ty(value).is_ref() && !self.holds_objects(self.f.ty(value)) {
            return Piece::Quoted(value, true);
        }
        let shown = self.text_of(vec![Piece::Value(value)]);
        Piece::Escaped(shown)
    }

    /// Writes pieces one after the other. Short text travels along with the value before.
    pub fn write(&mut self, pieces: Vec<Piece>) {
        let (mut pending, mut value) = (String::new(), None);
        for piece in pieces {
            match piece {
                Piece::Text(text) => pending += &text,
                piece => self.write_piece(value.replace(piece), std::mem::take(&mut pending)),
            }
        }
        self.write_piece(value, pending);
    }

    fn write_piece(&mut self, value: Option<Piece>, text: String) {
        const MOST: usize = 7;
        // Whether the text after it can go along.
        let mut goes_along = false;
        let value = match value {
            Some(Piece::Own(own)) => Some(Piece::Same(self.own_text(own))),
            Some(Piece::AnyOf(own)) => return self.write_by_type(own, &text),
            value => value,
        };
        match value {
            Some(Piece::Formatted(value, format, [width, precision])) => {
                let routine = match self.f.ty(value) {
                    Type::Float => Routine::FormatFloat,
                    Type::Text => Routine::FormatText,
                    _ => Routine::FormatInt,
                };
                let Format { fill, align, sign, alternate, group, kind, .. } = format;
                let packed = format::Format { fill, align, sign, alternate, group, kind }.pack();
                let packed = self.int(packed);
                self.call_routine(routine, &[value, packed, width, precision], Type::Nothing);
            }
            Some(Piece::Quoted(value, only_ascii)) if self.is_text(value) => {
                let how = self.int(if only_ascii { format::QUOTED_ASCII } else { format::QUOTED });
                self.call_routine(Routine::PrintQuoted, &[value, how], Type::Nothing);
            }
            Some(Piece::Escaped(value)) => {
                let how = self.int(format::ESCAPED);
                self.call_routine(Routine::PrintQuoted, &[value, how], Type::Nothing);
            }
            Some(Piece::Same(value) | Piece::Value(value) | Piece::Quoted(value, _)) => {
                goes_along = text.len() <= MOST;
                let value = self.boxed(value);
                let routine = match self.f.ty(value) {
                    Type::Float => Routine::PrintFloat,
                    Type::Bool => Routine::PrintBool,
                    Type::Text => Routine::PrintString,
                    Type::Ref(_) => Routine::PrintObject,
                    _ => Routine::PrintInt,
                };
                let mut tail = [0; 8];
                if goes_along {
                    tail[..text.len()].copy_from_slice(text.as_bytes());
                    tail[MOST] = text.len() as u8;
                }
                let value = self.widen(value);
                let tail = self.int(i64::from_le_bytes(tail));
                self.call_routine(routine, &[value, tail], Type::Nothing);
            }
            Some(Piece::Text(_) | Piece::Own(_) | Piece::AnyOf(_)) | None => {}
        }
        if !text.is_empty() && !goes_along {
            let text = self.text(text);
            self.emit(Op::Print(text), Type::Nothing);
        }
    }

    /// The message of an `assert`, which is only computed if it is needed.
    pub fn explain(&mut self, holds: Val, message: ExprId) {
        let (wrong, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(holds, self.target(go_on), self.target(wrong)));
        self.start(wrong);
        if self.fail_assertion(message) {
            return self.start(go_on);
        }
        let value = self.value_or_nothing(message);
        let text = match value {
            Some(value) => {
                let piece = self.piece(value, self.program.checked.ty(message), false);
                self.text_of(vec![piece])
            }
            None => self.literal_text("None"),
        };
        self.call_routine(Routine::NotTrue, &[text], Type::Nothing);
        self.end(End::Never);
        self.start(go_on);
    }

    /// `place += more` for the text in an attribute or an item, which `take` finds. If
    /// nothing in between can change it, it is taken out, so that it can grow in place.
    pub fn grow(&mut self, old: Val, right: ExprId, op: BinaryOp) -> (Val, bool) {
        let is_quiet = op == BinaryOp::Add && self.is_quiet(right);
        let more = self.value(right);
        let old = if is_quiet { self.release(old) } else { old };
        (self.text_operator(op, old, more), is_quiet)
    }

    /// The length of a text, which never changes.
    pub fn text_length(&mut self, text: Val) -> Val {
        match (self.known_text(text).map(|text| text.chars().count()), self.f.op(text)) {
            (Some(count), _) => self.int(count as i64),
            (_, Op::Runtime(Routine::Letter, _)) => self.int(1),
            _ => {
                if let Some(length) = self.recall(text, What::Part(Part::Length)) {
                    return length;
                }
                let length = self.emit(Op::Part(Part::Length, text), Type::Int);
                self.remember(text, What::Part(Part::Length), length);
                length
            }
        }
    }

    /// Whether a text has anything in it.
    pub fn has_letters(&mut self, text: Val) -> Val {
        let (length, zero) = (self.text_length(text), self.int(0));
        match self.known_int(length) {
            Some(length) => self.constant(Constant::Bool(length != 0)),
            None => self.compare_ints(Order::Ne, length, zero),
        }
    }
}

/// The int with these digits, if 64 bits are enough.
fn whole(is_negative: bool, digits: &[u8], base: u32) -> Option<i64> {
    let sign = if is_negative { -1 } else { 1 };
    digits.iter().try_fold(0_i64, |value, &digit| {
        let digit = (digit as char).to_digit(base)? as i64;
        value.checked_mul(base.into())?.checked_add(sign * digit)
    })
}

/// The routine for a method that says something about all letters of a text.
fn test_named(name: &str) -> Option<Routine> {
    use Routine::*;
    Some(match name {
        "isalnum" => TextIsAlnum,
        "isalpha" => TextIsAlpha,
        "isascii" => TextIsAscii,
        "isdecimal" => TextIsDecimal,
        "isdigit" => TextIsDigit,
        "isidentifier" => TextIsIdentifier,
        "islower" => TextIsLower,
        "isnumeric" => TextIsNumeric,
        "isprintable" => TextIsPrintable,
        "isspace" => TextIsSpace,
        "istitle" => TextIsTitle,
        "isupper" => TextIsUpper,
        _ => return None,
    })
}
