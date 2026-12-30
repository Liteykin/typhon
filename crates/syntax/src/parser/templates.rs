//! `t"n is {n!r:>5}"`, which is `Template("n is ", Interpolation(n, "n", "r", ">5"))`.

use super::{Parser, Result, Shown, append};
use crate::token::Kind;
use crate::tree::{Conversion, Expr, ExprId};
use std::borrow::Cow;
use typhon_base::{Diagnostic, Span};

impl<'a> Parser<'a> {
    /// One or more t-strings side by side.
    pub(super) fn template(&mut self) -> Result<ExprId> {
        let file = self.source.module("string.templatelib").expect("it is a part of the library");
        self.library_file(file)?;
        let (lo, mut parts, mut text) = (self.tok.lo, vec![], Cow::Borrowed(""));
        while self.is(Kind::Template) {
            self.advance();
            while !self.is(Kind::FormatEnd) {
                if self.is(Kind::Piece) {
                    let more = self.lexer.piece_value(self.tok)?;
                    self.advance();
                    append(&mut text, more);
                    continue;
                }
                let shown = self.shown()?;
                if let Some(source) = shown.source {
                    append(&mut text, Cow::Borrowed(source));
                }
                if !text.is_empty() {
                    parts.push(self.text(std::mem::take(&mut text), shown.lo));
                }
                parts.push(self.interpolation(file, shown));
            }
            self.advance();
        }
        if matches!(self.tok.kind, Kind::Str | Kind::Bytes | Kind::Format) {
            return Err(self.mixed_with_template(self.span()));
        }
        if !text.is_empty() {
            parts.push(self.text(text, lo));
        }
        let template = self.of_library(file, "Template");
        Ok(self.call_with(template, &parts, lo))
    }

    fn interpolation(&mut self, file: usize, Shown { value, expression, how, format, lo, .. }: Shown<'a>) -> ExprId {
        let format = format.unwrap_or_else(|| self.text(Cow::Borrowed(""), lo));
        let expression = self.text(Cow::Borrowed(expression), lo);
        let how = match how {
            Conversion::None | Conversion::Whole | Conversion::Number => self.add(Expr::NoneValue, lo),
            Conversion::Str => self.text(Cow::Borrowed("s"), lo),
            Conversion::Repr => self.text(Cow::Borrowed("r"), lo),
            Conversion::Ascii => self.text(Cow::Borrowed("a"), lo),
        };
        let interpolation = self.of_library(file, "Interpolation");
        self.call_with(interpolation, &[value, expression, how, format], lo)
    }

    #[cold]
    pub(super) fn mixed_with_template(&self, span: Span) -> Box<Diagnostic> {
        let problem = Diagnostic::new("E0101", "a t-string can't be next to another kind of string", span, "");
        Box::new(problem.help("add a `t` before each of them"))
    }
}
