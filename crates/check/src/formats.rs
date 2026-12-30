//! What can stand after the colon in `f"{x:>+10,.2f}"`.

use crate::Ty;
use typhon_syntax::{Conversion, Expr, ExprId, Tree};

/// How wide or how exact something is written.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Amount {
    None,
    Known(u32),
    /// The value of an expression, as in `{x:{width}}`.
    Value(ExprId),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Format {
    pub fill: char,
    /// `<`, `>`, `^`, `=`, or 0 if it isn't given.
    pub align: u8,
    /// `+`, `-` or a space.
    pub sign: u8,
    pub alternate: bool,
    /// `,`, `_`, or 0.
    pub group: u8,
    /// The letter at the end, or 0.
    pub kind: u8,
    pub width: Amount,
    pub precision: Amount,
}

/// Stands for a value in a format. It is not a character that a source can contain.
const VALUE: char = '\0';

impl Format {
    pub const PLAIN: Format = Format {
        fill: ' ',
        align: 0,
        sign: b'-',
        alternate: false,
        group: 0,
        kind: 0,
        width: Amount::None,
        precision: Amount::None,
    };

    /// Reads a format, or says what is wrong with it. `None` if there is nothing in it.
    pub fn read(tree: &Tree, id: ExprId) -> Result<Option<Format>, String> {
        let (mut text, mut values) = (String::new(), vec![]);
        let mut add = |id: ExprId| match tree[id] {
            Expr::Str(part) => text += &tree.texts[part as usize],
            Expr::Show { value, how: Conversion::None, format: None } => {
                text.push(VALUE);
                values.push(value);
            }
            _ => text.push('?'),
        };
        match tree[id] {
            Expr::Join(parts) => tree.items[parts.range()].iter().for_each(|&part| add(part)),
            _ => add(id),
        }
        if text.is_empty() { Ok(None) } else { Format::parse(&text, &values).map(Some) }
    }

    fn parse(text: &str, values: &[ExprId]) -> Result<Format, String> {
        let shown = text.replace(VALUE, "{...}");
        let mut values = values.iter().copied();
        let mut rest = text;
        let mut format = Format::PLAIN;
        let is_align = |c: Option<char>| c.is_some_and(|c| "<>^=".contains(c));
        let mut letters = text.chars();
        let (first, second) = (letters.next(), letters.next());
        let mut has_fill = false;
        if is_align(second) && first != Some(VALUE) {
            (format.fill, format.align) = (first.unwrap_or(' '), second.unwrap_or(' ') as u8);
            has_fill = true;
            rest = letters.as_str();
        } else if is_align(first) {
            format.align = first.unwrap_or(' ') as u8;
            rest = &text[1..];
        }
        let mut take = |set: &str| {
            let c = rest.chars().next().filter(|&c| set.contains(c))?;
            rest = &rest[c.len_utf8()..];
            Some(c as u8)
        };
        format.sign = take("+- ").unwrap_or(b'-');
        if take("z").is_some() {
            return Err("`z` in a format is not supported yet".into());
        }
        format.alternate = take("#").is_some();
        if take("0").is_some() {
            if !has_fill {
                format.fill = '0';
            }
            if format.align == 0 {
                // Only for numbers. Text starts at the left either way.
                format.align = b'=';
            }
        }
        let mut amount = |rest: &mut &str| -> Result<Amount, String> {
            if let Some(after) = rest.strip_prefix(VALUE) {
                *rest = after;
                return Ok(values.next().map_or(Amount::None, Amount::Value));
            }
            let size = rest.bytes().take_while(u8::is_ascii_digit).count();
            let digits = &rest[..size];
            *rest = &rest[size..];
            match digits {
                "" => Ok(Amount::None),
                _ => digits.parse().map(Amount::Known).map_err(|_| format!("`{digits}` is too large")),
            }
        };
        format.width = amount(&mut rest)?;
        if let Some(sign @ (b',' | b'_')) = rest.bytes().next() {
            format.group = sign;
            rest = &rest[1..];
        }
        if let Some(after) = rest.strip_prefix('.') {
            rest = after;
            format.precision = amount(&mut rest)?;
            if let Some(separator @ (',' | '_')) = rest.chars().next() {
                return Err(format!("`{separator}` between the digits after a `.` is not supported yet"));
            }
            if format.precision == Amount::None {
                return Err("there is no number after the `.` in this format".into());
            }
        }
        let mut letters = rest.chars();
        match (letters.next(), letters.next()) {
            (None, _) => Ok(format),
            (Some(kind), None) if "bcdeEfFgGosxX%".contains(kind) => Ok(Format { kind: kind as u8, ..format }),
            (Some('n'), None) => Err("the format `n` is not supported yet".into()),
            _ => Err(format!("`{shown}` isn't a valid format")),
        }
    }

    /// The format that fits a type, or what doesn't.
    pub fn of(self, ty: Ty) -> Result<Format, String> {
        let wrong =
            |what: &str| Err(format!("{what} doesn't work on {}", if ty == Ty::Str { "text" } else { "an `int`" }));
        let kind = self.kind as char;
        let is_float = matches!(self.kind, b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'%');
        match ty {
            Ty::Str => {
                // A zero before the width only fills up numbers with a sign first.
                let align = if self.align == b'=' && self.fill == '0' { 0 } else { self.align };
                match () {
                    _ if !matches!(self.kind, 0 | b's') => wrong(&format!("the format `{kind}`")),
                    _ if self.sign != b'-' => wrong("a sign"),
                    _ if self.alternate => wrong("`#`"),
                    _ if self.group != 0 => wrong(&format!("`{}`", self.group as char)),
                    _ if align == b'=' => wrong("`=`"),
                    _ => Ok(Format { align, ..self }),
                }
            }
            Ty::Int | Ty::Bool if !is_float => match () {
                _ if self.kind == b's' => wrong("the format `s`"),
                _ if self.precision != Amount::None => wrong("a number of digits after a `.`"),
                _ if self.kind == b'c' && (self.group != 0 || self.sign != b'-' || self.alternate) => {
                    Err("the format `c` only takes a width".into())
                }
                _ if self.group == b',' && matches!(self.kind, b'b' | b'o' | b'x' | b'X') => {
                    Err(format!("the format `{kind}` takes `_` between digits, not `,`"))
                }
                _ => Ok(self),
            },
            Ty::Int | Ty::Bool | Ty::Float => match self.kind {
                0 => Ok(self),
                _ if is_float => Ok(self),
                _ => Err(format!("the format `{kind}` doesn't work on a `float`")),
            },
            _ => Ok(self),
        }
    }

    /// Whether there is any type at all that it works on.
    pub fn of_any(self) -> Result<(), String> {
        let is_for_text = matches!(self.kind, 0 | b's');
        let own = self.of(if is_for_text { Ty::Str } else { Ty::Int }).map(drop);
        own.or_else(|problem| self.of(if is_for_text { Ty::Int } else { Ty::Float }).map(drop).map_err(|_| problem))
    }

    /// All that can be wrong with it for a value: the letter, the sign, `#`, what is between
    /// digits, `=` and `.`, with a `-` for each one that isn't there.
    pub fn parts(self) -> String {
        let letter = |c: u8| if c == 0 { '-' } else { c as char };
        let only = |holds: bool, c: char| if holds { c } else { '-' };
        let is_exact = self.precision != Amount::None;
        let (form, align) = (only(self.alternate, '#'), only(self.align == b'=', '='));
        [letter(self.kind), self.sign as char, form, letter(self.group), align, only(is_exact, '.')].iter().collect()
    }

    pub fn is_float(self, ty: Ty) -> bool {
        ty == Ty::Float || matches!(self.kind, b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'%')
    }
}
