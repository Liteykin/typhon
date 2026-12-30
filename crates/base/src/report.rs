//! What a message about the code consists of. A diagnostic points at the user's code,
//! says why, and offers a fix.

use crate::{Source, Span};

#[derive(Clone)]
pub struct Label {
    pub span: Span,
    pub text: String,
}

/// A suggested change. The edits all lie on one line.
#[derive(Clone)]
pub struct Help {
    pub text: String,
    pub edits: Vec<(Span, String)>,
    /// Whether a program that works does the same with these edits, so that nobody has to think
    /// about them. `typhon check --fix` only makes such edits.
    pub is_safe: bool,
}

#[derive(Clone)]
pub struct Diagnostic {
    /// Codes are permanent: 01 syntax, 02 types, 03 names and flow, 04 strict mode, 09 not supported yet.
    pub code: &'static str,
    pub title: String,
    pub main: Label,
    pub others: Vec<Label>,
    pub notes: Vec<String>,
    pub help: Option<Help>,
}

impl Diagnostic {
    pub fn new(code: &'static str, title: impl Into<String>, span: Span, label: impl Into<String>) -> Self {
        Diagnostic {
            code,
            title: title.into(),
            main: Label { span, text: label.into() },
            others: vec![],
            notes: vec![],
            help: None,
        }
    }

    /// Valid Python that this version of Typhon can't compile yet.
    pub fn unsupported(what: &str, span: Span) -> Self {
        Diagnostic::new("E0901", format!("{what} not supported yet"), span, "")
    }

    pub fn also(mut self, span: Span, text: impl Into<String>) -> Self {
        self.others.push(Label { span, text: text.into() });
        self
    }

    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.notes.push(text.into());
        self
    }

    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = Some(Help { text: text.into(), edits: vec![], is_safe: false });
        self
    }

    pub fn fix(mut self, text: impl Into<String>, edits: Vec<(Span, String)>) -> Self {
        self.help = Some(Help { text: text.into(), edits, is_safe: false });
        self
    }

    /// The same for edits that `typhon check --fix` can make by itself.
    pub fn safe_fix(self, text: impl Into<String>, edits: Vec<(Span, String)>) -> Self {
        let mut problem = self.fix(text, edits);
        problem.help.iter_mut().for_each(|help| help.is_safe = true);
        problem
    }
}

impl Diagnostic {
    /// The same with the places where the user wrote everything.
    pub fn written(mut self, source: &Source) -> Self {
        for label in std::iter::once(&mut self.main).chain(&mut self.others) {
            label.span = source.written(label.span);
        }
        if let Some(help) = &mut self.help {
            for (span, _) in &mut help.edits {
                *span = source.written(*span);
            }
            // Nobody can change the code around an example.
            help.edits.retain(|(span, _)| *span != Span::default());
        }
        self
    }
}

/// "a, b or c", for lists in messages.
pub fn listed(items: &[&str], joiner: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [start @ .., last] => format!("{} {joiner} {last}", start.join(", ")),
    }
}
