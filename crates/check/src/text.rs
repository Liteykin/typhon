//! Text: its methods, f-strings, and the functions that make text or read it.

use crate::dynamic::Need;
use crate::formats::{Amount, Format};
use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, BinaryOp, Builtin, Conversion, Expr, ExprId, Filler, Like, List, Sym};

/// What an argument of a method of text can be, and what it is when it is left out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Takes {
    Text,
    /// Text, or a tuple of texts of which one is enough.
    Any,
    /// Text or `None`, which also is the default.
    MaybeText,
    /// A space, if it is left out.
    Fill,
    Int,
    /// A whole number with a default.
    IntOr(i64),
    /// A place in the text, or `None`, with a default.
    Place(i64),
    Flag,
    /// Several texts, one by one.
    Texts,
}

impl Takes {
    pub fn is_optional(self) -> bool {
        !matches!(self, Takes::Text | Takes::Any | Takes::Int | Takes::Texts)
    }
}

/// What a method of text gives.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gives {
    Text,
    Int,
    Bool,
    /// `list[str]`
    Texts,
    /// Three texts.
    Three,
}

/// A method of text: its name, its arguments with their names, and what it gives. An
/// argument without a name can only be given by its position.
pub struct TextMethod {
    pub name: &'static str,
    pub takes: &'static [(&'static str, Takes)],
    pub gives: Gives,
}

const fn method(name: &'static str, takes: &'static [(&'static str, Takes)], gives: Gives) -> TextMethod {
    TextMethod { name, takes, gives }
}

const TEXT: (&str, Takes) = ("", Takes::Text);
const FROM: (&str, Takes) = ("", Takes::Place(0));
const TO: (&str, Takes) = ("", Takes::Place(i64::MAX));
const FIND: &[(&str, Takes)] = &[TEXT, FROM, TO];
const TEST: &[(&str, Takes)] = &[("", Takes::Any), FROM, TO];
const PAD: &[(&str, Takes)] = &[("", Takes::Int), ("", Takes::Fill)];
const STRIP: &[(&str, Takes)] = &[("", Takes::MaybeText)];
const SPLIT: &[(&str, Takes)] = &[("sep", Takes::MaybeText), ("maxsplit", Takes::IntOr(-1))];

impl TextMethod {
    pub const ALL: [TextMethod; 46] = [
        method("capitalize", &[], Gives::Text),
        method("casefold", &[], Gives::Text),
        method("center", PAD, Gives::Text),
        method("count", FIND, Gives::Int),
        method("endswith", TEST, Gives::Bool),
        method("expandtabs", &[("tabsize", Takes::IntOr(8))], Gives::Text),
        method("find", FIND, Gives::Int),
        method("index", FIND, Gives::Int),
        method("isalnum", &[], Gives::Bool),
        method("isalpha", &[], Gives::Bool),
        method("isascii", &[], Gives::Bool),
        method("isdecimal", &[], Gives::Bool),
        method("isdigit", &[], Gives::Bool),
        method("isidentifier", &[], Gives::Bool),
        method("islower", &[], Gives::Bool),
        method("isnumeric", &[], Gives::Bool),
        method("isprintable", &[], Gives::Bool),
        method("isspace", &[], Gives::Bool),
        method("istitle", &[], Gives::Bool),
        method("isupper", &[], Gives::Bool),
        method("join", &[("", Takes::Texts)], Gives::Text),
        method("ljust", PAD, Gives::Text),
        method("lower", &[], Gives::Text),
        method("lstrip", STRIP, Gives::Text),
        method("partition", &[TEXT], Gives::Three),
        method("removeprefix", &[TEXT], Gives::Text),
        method("removesuffix", &[TEXT], Gives::Text),
        method("replace", &[TEXT, TEXT, ("count", Takes::IntOr(-1))], Gives::Text),
        method("rfind", FIND, Gives::Int),
        method("rindex", FIND, Gives::Int),
        method("rjust", PAD, Gives::Text),
        method("rpartition", &[TEXT], Gives::Three),
        method("rsplit", SPLIT, Gives::Texts),
        method("rstrip", STRIP, Gives::Text),
        method("split", SPLIT, Gives::Texts),
        method("splitlines", &[("keepends", Takes::Flag)], Gives::Texts),
        method("startswith", TEST, Gives::Bool),
        method("strip", STRIP, Gives::Text),
        method("swapcase", &[], Gives::Text),
        method("title", &[], Gives::Text),
        method("upper", &[], Gives::Text),
        method("zfill", &[("", Takes::Int)], Gives::Text),
        // Known, but not possible yet.
        method("encode", &[], Gives::Text),
        method("format", &[], Gives::Text),
        method("format_map", &[], Gives::Text),
        method("translate", &[], Gives::Text),
    ];

    pub fn named(name: &str) -> Option<&'static TextMethod> {
        const ALL: &[TextMethod] = &TextMethod::ALL;
        ALL.iter().find(|m| m.name == name)
    }

    /// The arguments in the order of `takes`.
    pub fn arrange(&self, args: &[Arg], name: impl Fn(&Arg) -> String) -> Vec<Option<ExprId>> {
        let mut all = vec![None; self.takes.len()];
        for (index, arg) in args.iter().enumerate() {
            let at = match arg.name {
                None => Some(index),
                Some(_) => self.takes.iter().position(|t| t.0 == name(arg)),
            };
            if let Some(place) = at.and_then(|at| all.get_mut(at)) {
                *place = Some(arg.value);
            }
        }
        all
    }
}

impl Checker<'_, '_> {
    pub(crate) fn text_method(&mut self, id: ExprId, name: &str, args: &[Arg]) -> Ty {
        let span = self.tree.span(id);
        let method = TextMethod::named(name).expect("the caller looked it up");
        let by_library = match name {
            "format" => self.becomes_library_call(id, "_any_fill", Source::ANY),
            "format_map" => self.becomes_library_call(id, "_any_fill_from", Source::ANY),
            _ => None,
        };
        if let Some(ty) = by_library {
            return ty;
        }
        for arg in args {
            if self.out.types[arg.value.index()] != Ty::Unknown
                && method.takes.first().map(|t| t.1) != Some(Takes::Texts)
            {
                self.value(arg.value);
            }
        }
        if name == "format" {
            let problem = Diagnostic::unsupported(&format!("the method `{name}` of text is"), span);
            self.report(problem.help("an f-string can do the same"));
            return Ty::Unknown;
        }
        let count = args.iter().take_while(|a| a.name.is_none()).count();
        for (index, arg) in args.iter().enumerate().skip(count) {
            let Some(label) = arg.name else { continue };
            let (text, at) = (self.tree.name(label), self.tree.name_span(label));
            match method.takes.iter().position(|t| t.0 == text) {
                Some(place)
                    if place < count
                        || args[count..index].iter().any(|a| a.name.is_some_and(|n| n.sym == label.sym)) =>
                {
                    self.report(Diagnostic::new("E0205", format!("`{text}` is given twice"), at, ""));
                }
                Some(_) => {}
                None => self.no_named(name, &[*arg]),
            }
        }
        let given = method.arrange(args, |arg| arg.name.map_or(String::new(), |n| self.tree.name(n).to_string()));
        let most = method.takes.len();
        let least = method.takes.iter().filter(|t| !t.1.is_optional()).count();
        if count > most || given[..least].contains(&None) {
            let wants = match (least, most) {
                (_, 0) => "no arguments".to_string(),
                (a, b) if a == b => format!("{a} argument{}", if a == 1 { "" } else { "s" }),
                (a, b) => format!("{a} to {b} arguments"),
            };
            let title = format!("`{name}` takes {wants}, not {}", args.len());
            self.report(Diagnostic::new("E0205", title, span, ""));
            return Ty::Unknown;
        }
        if let (Some((_, Takes::Texts)), &[Some(texts)]) = (method.takes.first(), &given[..])
            && let Some(ty) = self.any_join(id, texts)
        {
            return ty;
        }
        for (&(_, takes), value) in method.takes.iter().zip(given) {
            let Some(value) = value else { continue };
            self.text_argument(takes, value);
        }
        match method.gives {
            Gives::Text => Ty::Str,
            Gives::Int => Ty::Int,
            Gives::Bool => Ty::Bool,
            Gives::Texts => self.out.known.list_of(Ty::Str),
            Gives::Three => self.out.known.tuple_of(vec![Ty::Str; 3]),
        }
    }

    fn text_argument(&mut self, takes: Takes, value: ExprId) {
        if let Takes::Int | Takes::IntOr(_) | Takes::Place(_) = takes {
            self.whole(value);
        }
        let found = self.plain(value);
        let wanted = match takes {
            Takes::Text | Takes::Fill => Ty::Str,
            Takes::Any if self.out.known.same_parts(found) == Some(Ty::Str) => return,
            Takes::Any => Ty::Str,
            Takes::MaybeText | Takes::Place(_) if found == Ty::None => return,
            Takes::MaybeText => self.out.known.maybe(Ty::Str),
            Takes::Int | Takes::IntOr(_) | Takes::Place(_) if found == Ty::Bool => return,
            Takes::Int | Takes::IntOr(_) | Takes::Place(_) => Ty::Int,
            Takes::Flag if found == Ty::Int => return,
            Takes::Flag => Ty::Bool,
            Takes::Texts => {
                if matches!(found, Ty::Empty(Kind::List) | Ty::Unknown) {
                    let texts = self.out.known.list_of(Ty::Str);
                    self.adopt(value, texts);
                }
                let item = self.items(value);
                // `join` collects them first.
                self.out.known.list_of(Ty::Str);
                if let Ty::Class(class) = item
                    && self.plain_type(item) == Ty::Str
                {
                    let method = self.plain_method(class).expect("something says which text it is");
                    self.note_call(value, method);
                    self.out.plain_items.insert(value, method);
                } else if item != Ty::Str && item != Ty::Unknown {
                    let title =
                        format!("`join` puts texts together, and these are of type `{}`", self.out.known.name(item));
                    let problem = Diagnostic::new("E0201", title, self.tree.span(value), "");
                    self.report(match item.is_number() {
                        true => problem.help("turn each one into text: `join(str(x) for x in ...)`"),
                        false => problem,
                    });
                }
                return;
            }
        };
        self.fit(value, wanted, None);
    }

    /// `{value!r:format}` in an f-string.
    pub(crate) fn show(&mut self, id: ExprId, value: ExprId, how: Conversion, format: Option<ExprId>) -> Ty {
        if matches!(how, Conversion::None | Conversion::Str) && format.is_none() {
            self.shows_type(value);
        }
        self.value(value);
        self.settle(value);
        let mut ty = self.operand_as_number(value, how, format);
        if how == Conversion::None
            && format.is_some()
            && self.is_based(ty)
            && let Ty::Class(_) = self.plain_type(ty)
        {
            ty = self.plain_for(value, &[Sym::FORMAT]);
        }
        if how == Conversion::None && self.own_format(id, value, ty, format) {
            return Ty::Str;
        }
        if let Some(format) = format.filter(|&format| self.is_text_only(format)) {
            let name = match how {
                Conversion::Str => "_formatted_str",
                Conversion::Repr => "_formatted_repr",
                Conversion::Ascii => "_formatted_ascii",
                Conversion::None | Conversion::Whole | Conversion::Number => "_formatted",
            };
            return self.format_later(id, name, value, format);
        }
        let how = match ty {
            Ty::Class(class)
                if format.is_some()
                    && how == Conversion::None
                    && self.tree.classes[class as usize].is_shown_first() =>
            {
                Conversion::Str
            }
            _ => how,
        };
        let ty = match ty {
            Ty::Class(class) if format.is_some() && how == Conversion::None => self.plain_to_format(value, class),
            Ty::Class(_) if matches!(how, Conversion::Whole | Conversion::Number) => self.plain(value),
            Ty::Union(_) if format.is_some() && how == Conversion::None && self.formats_plain(ty) => {
                self.plain_for(value, &[Sym::FORMAT])
            }
            ty => ty,
        };
        let shown = match how {
            Conversion::None | Conversion::Number => ty,
            Conversion::Whole if self.asks_library(value) => return Ty::Str,
            Conversion::Whole if ty == Ty::Unknown => {
                self.hint(value, Ty::Int);
                ty
            }
            Conversion::Whole if ty.is_number() => Ty::Int,
            Conversion::Whole => {
                if self.out.known.sure(ty).is_number() {
                    self.might_be_none(value);
                } else {
                    let title = format!("`%d` wants a number, not {}", self.a(ty));
                    self.report(Diagnostic::new("E0207", title, self.tree.span(value), ""));
                }
                return Ty::Str;
            }
            _ => Ty::Str,
        };
        self.can_show(value, ty, matches!(how, Conversion::Repr | Conversion::Ascii));
        if let Some(format) = format {
            self.formatted(id, shown, format);
        }
        Ty::Str
    }

    /// Whether nothing is known about a format but that it is a text: `f"{x:{how}}"`.
    fn is_text_only(&self, format: ExprId) -> bool {
        let Expr::Join(parts) = self.tree[format] else { return false };
        let is_text = |id: ExprId| self.plain_type(self.out.known.sure(self.out.types[id.index()])) == Ty::Str;
        self.tree.items[parts.range()].iter().any(|&part| match self.tree[part] {
            Expr::Str(_) => false,
            Expr::Show { value, how: Conversion::None, format: None } => is_text(value) || self.asks_library(value),
            _ => true,
        })
    }

    /// A format that only a running program can read.
    fn format_later(&mut self, id: ExprId, name: &str, value: ExprId, format: ExprId) -> Ty {
        self.value(format);
        self.becomes_library_call_with(id, name, Source::ANY, &[value, format]).unwrap_or_else(|| {
            let what = "a format that is only known while running is";
            self.report(Diagnostic::unsupported(what, self.tree.span(format)));
            Ty::Str
        })
    }

    /// The type of a value to show. After a `%`, an object can stand for the number that is wanted.
    fn operand_as_number(&mut self, value: ExprId, how: Conversion, format: Option<ExprId>) -> Ty {
        let ty = self.out.types[value.index()];
        if !matches!(ty, Ty::Class(_)) || self.plain_type(ty) != ty {
            return ty;
        }
        let kind = || Some(Format::read(self.tree, format?).ok()??.kind);
        match how {
            Conversion::Whole => self.as_number_by(value, &[(Sym::INT, Ty::Int), (Sym::INDEX, Ty::Int)]),
            Conversion::Number if matches!(kind(), Some(b'x' | b'X' | b'o')) => self.as_number(value, &[Ty::Int]),
            Conversion::Number => self.as_number(value, &[Ty::Float]),
            _ => return ty,
        };
        self.out.types[value.index()]
    }

    /// Whether a format takes the value of each member that is in a union.
    fn formats_plain(&self, union: Ty) -> bool {
        self.out.known.choices(union).into_iter().all(|ty| match ty {
            Ty::Class(class) => self.tree.classes[class as usize].like.is_plain(),
            _ => true,
        })
    }

    /// `f"{color:>10}"` takes the text of a member, unless it looks like its value.
    fn plain_to_format(&mut self, value: ExprId, class: u16) -> Ty {
        let of = &self.tree.classes[class as usize];
        match of.like {
            _ if self.is_based(Ty::Class(class)) => self.plain_for(value, &[Sym::FORMAT]),
            _ if !of.is_enum() => Ty::Class(class),
            Like::Int { is_plain: true } | Like::Text { is_plain: true } => self.plain(value),
            _ => {
                self.plain_by(value, class, Sym::STR, Ty::Str);
                Ty::Str
            }
        }
    }

    /// `"..." % values` or `"...".format(values)`, whose pieces are checked already.
    pub(crate) fn filled(&mut self, id: ExprId, items: List, values: u32, by: Filler) -> Ty {
        let (given, pieces) = self.tree.items[items.range()].split_at(values as usize);
        if by != Filler::Arguments && self.can_format() && pieces.iter().any(|&piece| self.is_open(piece)) {
            return self.any_format(id, given, by);
        }
        if by == Filler::Arguments
            && let Some(&open) = pieces.iter().find(|&&piece| self.is_open(piece))
        {
            let what = "`%d` with an `Any` from a dictionary that is written out is";
            self.report(Diagnostic::unsupported(what, self.tree.span(open)).help("`int(...)` makes a number of it"));
        }
        for &value in &self.tree.items[items.range()][..values as usize] {
            self.value(value);
            self.settle(value);
        }
        Ty::Str
    }

    /// Whether only a running program knows if a piece of a format with `%` gets what it needs.
    fn is_open(&self, piece: ExprId) -> bool {
        let Expr::Show { value, how, .. } = self.tree[piece] else { return false };
        match self.tree[value] {
            Expr::Operand { of, .. } => self.asks_library(of) || self.has_any_length(of),
            _ => how == Conversion::Whole && self.asks_library(value),
        }
    }

    /// Whether this is a tuple of which only a running program knows how many parts it has.
    fn has_any_length(&self, id: ExprId) -> bool {
        let (known, ty) = (&self.out.known, self.out.types[id.index()]);
        known.kind(ty) == Some(Kind::Tuple) && known.parts(ty).is_none()
    }

    /// Whether the library's own formatting with `%` is there, which programs with `Any` have.
    fn can_format(&self) -> bool {
        self.find_helper("_any_format").is_some()
    }

    /// What one place in a format with `%` gets.
    pub(crate) fn operand(&mut self, of: ExprId, index: u16, count: u16) -> Ty {
        self.plain_tuple(of);
        self.value(of);
        let ty = self.settle(of);
        if ty == Ty::Unknown || self.asks_library(of) {
            return Ty::Unknown;
        }
        if self.has_any_length(of) {
            if !self.can_format() && index == 0 {
                let what = "a format with `%` for a tuple of any length is";
                self.report(Diagnostic::unsupported(what, self.tree.span(of)));
            }
            return Ty::Unknown;
        }
        if let Ty::Union(_) = self.out.known.sure(ty)
            && self.might_be_other(of, ty, |_, ty| !matches!(ty, Ty::Tuple(_)))
        {
            return Ty::Unknown;
        }
        if self.out.known.sure(ty) != ty && matches!(self.out.known.sure(ty), Ty::Tuple(_)) {
            self.might_be_none(of);
            return Ty::Unknown;
        }
        let gets = match self.out.known.parts(ty) {
            Some(parts) if parts.len() == count as usize => return parts[index as usize],
            Some(parts) => parts.len(),
            None if count == 1 => return ty,
            None => 1,
        };
        if index == 0 {
            let values = if count == 1 { "value" } else { "values" };
            let title = format!("the format wants {count} {values}, and gets {gets}");
            self.report(Diagnostic::new("E0207", title, self.tree.span(of), format!("this is {}", self.a(ty))));
        }
        Ty::Unknown
    }

    fn formatted(&mut self, id: ExprId, ty: Ty, format: ExprId) {
        let span = self.tree.span(format);
        let found = match Format::read(self.tree, format) {
            Ok(None) => return,
            Ok(Some(found)) => found,
            Err(problem) => return self.report(Diagnostic::new("E0207", problem, span, "")),
        };
        for amount in [found.width, found.precision] {
            let Amount::Value(value) = amount else { continue };
            self.fit_whole(value);
        }
        match ty {
            Ty::Unknown => {
                let kind = match found.kind {
                    b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'%' => Ty::Float,
                    b'd' | b'x' | b'X' | b'o' | b'b' | b'c' => Ty::Int,
                    _ if found.group != 0 || found.sign != b'-' => Ty::Int,
                    _ => return,
                };
                if let Expr::Show { value, .. } = self.tree[id] {
                    self.hint(value, kind);
                }
            }
            Ty::Int | Ty::Bool | Ty::Float | Ty::Str => {
                if let Err(problem) = found.of(ty) {
                    self.report(Diagnostic::new("E0207", problem, span, ""));
                }
            }
            Ty::Maybe(_) => {
                if let Expr::Show { value, .. } = self.tree[id] {
                    if self.has_any(value) {
                        if let Err(problem) = found.of_any() {
                            return self.report(Diagnostic::new("E0207", problem, span, ""));
                        }
                        return self.need(value, Need::Format(found));
                    }
                    self.might_be_none(value);
                }
            }
            Ty::Union(_) if self.out.known.choices(ty).iter().all(|ty| ty.is_number() || *ty == Ty::Str) => {
                let wrong = self.out.known.choices(ty).into_iter().find_map(|ty| found.of(ty).err());
                wrong.inspect(|problem| self.report(Diagnostic::new("E0207", problem.clone(), span, "")));
            }
            _ => {
                let title = format!("{} has no format", self.a(ty));
                let problem = Diagnostic::new("E0207", title, span, "");
                self.report(problem.help("`!s` before the `:` turns it into text first"));
            }
        }
    }

    /// Functions that are about text. Their arguments are values already.
    pub(crate) fn text_function(&mut self, id: ExprId, builtin: Builtin, args: &[(ExprId, Ty)]) -> Ty {
        let (name, span) = (builtin.name(), self.tree.span(id));
        let (least, most) = match builtin {
            Builtin::Str | Builtin::Input => (0, 1),
            Builtin::Format => (1, 2),
            _ => (1, 1),
        };
        if args.len() < least || args.len() > most {
            let wants = if least == most {
                "1 argument"
            } else if least == 0 {
                "at most 1 argument"
            } else {
                "1 or 2 arguments"
            };
            let title = format!("`{name}` takes {wants}, not {}", args.len());
            self.report(Diagnostic::new("E0205", title, span, ""));
            return Ty::Unknown;
        }
        let gives = if builtin == Builtin::Ord { Ty::Int } else { Ty::Str };
        let Some(&(value, ty)) = args.first() else { return gives };
        if ty == Ty::Unknown {
            return if self.clues.is_some() { gives } else { Ty::Unknown };
        }
        match builtin {
            Builtin::Ord => _ = self.fit(value, Ty::Str, None),
            Builtin::Chr | Builtin::Hex | Builtin::Oct | Builtin::Bin if ty != Ty::Bool => {
                if !self.is_based(ty) {
                    self.plain(value);
                }
                self.fit_whole(value);
            }
            Builtin::Chr | Builtin::Hex | Builtin::Oct | Builtin::Bin => {}
            _ => {
                let ty = self.settle(value);
                if builtin == Builtin::Format && self.own_format(id, value, ty, args.get(1).map(|arg| arg.0)) {
                    return Ty::Str;
                }
                if let Some(&(format, _)) = args.get(1)
                    && (!matches!(self.tree[format], Expr::Str(_) | Expr::Join(_)) || self.is_text_only(format))
                {
                    return self.format_later(id, "_formatted", value, format);
                }
                self.can_show(value, ty, matches!(builtin, Builtin::Repr | Builtin::Ascii));
                if let Some(&(format, _)) = args.get(1) {
                    self.formatted(id, ty, format);
                }
            }
        }
        gives
    }

    /// Something else was added to text.
    #[cold]
    pub(crate) fn only_text(&mut self, other: ExprId, ty: Ty) {
        if matches!(ty, Ty::Maybe(_)) && self.out.known.sure(ty) == Ty::Str {
            return self.might_be_none(other);
        }
        if ty == Ty::Unknown || self.might_be_other(other, ty, |_, ty| ty == Ty::Str) {
            return;
        }
        let title = format!("only text can be added to text, not {}", self.a(ty));
        let span = self.tree.span(other);
        let problem = Diagnostic::new("E0203", title, span, "");
        let text = self.source.snippet(span);
        if let Some(edits) = self.conversion_of_bytes(other, ty, Ty::Str) {
            return self.report(problem.fix("read it as text", edits));
        }
        self.report(match self.out.known.is_printable(ty) {
            true => problem.fix("turn it into text", vec![(span, format!("str({text})"))]),
            false => problem,
        });
    }

    /// `text op value`
    pub(crate) fn text_operation(
        &mut self,
        id: ExprId,
        op: BinaryOp,
        (l, left): (Ty, ExprId),
        (r, right): (Ty, ExprId),
    ) -> Ty {
        match (op, l, r) {
            (BinaryOp::Add, Ty::Str, Ty::Str) => return Ty::Str,
            (BinaryOp::Mul, Ty::Str, Ty::Int | Ty::Bool) | (BinaryOp::Mul, Ty::Int | Ty::Bool, Ty::Str) => {
                return Ty::Str;
            }
            (BinaryOp::Mod, Ty::Str, _) if self.can_format() => {
                return self.any_format(id, &[left, right], Filler::Whole);
            }
            (BinaryOp::Mod, Ty::Str, _) => {
                // The library can do it, once the program is read again.
                self.source.need_any();
                self.report(Diagnostic::unsupported("a format that isn't written out is", self.tree.span(id)));
                return Ty::Str;
            }
            (BinaryOp::Add, _, _) => {
                let (other, ty) = if l == Ty::Str { (right, r) } else { (left, l) };
                self.only_text(other, ty);
            }
            _ => {
                let title = format!("`{}` doesn't work on {} and {}", op.symbol(), self.a(l), self.a(r));
                self.report(Diagnostic::new("E0203", title, self.tree.span(id), ""));
            }
        }
        Ty::Unknown
    }
}
