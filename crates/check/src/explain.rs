//! Turns a type mismatch into an explanation and, where possible, a fix.

use crate::walk::Checker;
use crate::{Class, Kind, Ty};
use typhon_base::{Diagnostic, Span};
use typhon_syntax::{Arg, EACH_ITEM, Expr, ExprId, Gives, Name, Sym, Way};

impl Checker<'_, '_> {
    /// Reports a value whose type isn't the one that was declared.
    #[cold]
    pub(crate) fn mismatch(&mut self, id: ExprId, found: Ty, wanted: Ty, because: Option<(Span, &str)>) {
        if found == Ty::Unknown || wanted == Ty::Unknown {
            return;
        }
        self.note_wider(Some(id), self.tree.span(id), (found, wanted), because.map(|(span, _)| span));
        if self.out.known.sure(found) == wanted {
            self.presume(id);
            if !self.out.presumed.contains(&id) {
                self.might_be_none(id);
            }
            return;
        }
        if self.might_be_other(id, found, |known, ty| known.fits(ty, wanted)) {
            return;
        }
        if let Some(problem) = self.not_plain(id, wanted) {
            return self.report(problem);
        }
        let (a, b) = (self.a(wanted), self.a(found));
        if self.out.known.has_all_of(found, self.out.known.sure(wanted)) {
            let what = format!("{b} where {a} is wanted is");
            return self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
        }
        if let (Ty::Type(class) | Ty::ClassOf(class), Ty::Class(base)) = (found, self.out.known.sure(wanted))
            && self.out.known.is_exception(base)
            && self.out.known.is_below(class, base)
        {
            let what = "a class where an exception is wanted is";
            let edits = vec![(self.tree.span(id).after(), "()".into())];
            return self.report(Diagnostic::unsupported(what, self.tree.span(id)).fix("make one", edits));
        }
        let title = format!("expected {a}, found {b}");
        let is_item = self.is_each_item(id);
        let label = format!("{} {b}", if is_item { "each item is" } else { "this is" });
        let mut problem = Diagnostic::new("E0201", title, self.tree.span(id), label);
        if let Some((span, text)) = because {
            problem = problem.also(span, text);
        }
        let is_named = self.is_named_tuple(found) && self.is_plain_of(found, wanted);
        let is_member = is_named || self.plain_type(found) == wanted;
        if (found, wanted) == (Ty::Int, Ty::Float) || (found, wanted) == (Ty::Bool, Ty::Int) || is_member {
            let (from, to) = (self.out.known.name(found), self.out.known.name(wanted));
            problem = problem.note(format!("Python would keep it as `{from}`, and print it differently from `{to}`"));
        } else if let (Some(from), Some(to)) = (self.out.known.item(found), self.out.known.item(wanted))
            && to != from
            && self.out.known.sure(to) == from
        {
            problem = problem.note("whoever gets this list could put `None` into it".to_string());
        } else if let Some(name) = because.and_then(|(span, _)| self.two_forms(span, found, wanted)) {
            let text = format!("Python takes both here, but in this version the same `{name}` can't be both of them");
            problem = problem.note(text);
        }
        let problem = self.why_not(problem, found, wanted);
        let sure = self.out.known.sure(wanted);
        let edits = self.conversion(id, found, sure).or_else(|| self.conversion_of_bytes(id, found, sure));
        self.report(match edits.filter(|_| !is_item) {
            Some(edits) => problem.fix("convert it", edits),
            None if (found, wanted) == (Ty::Float, Ty::Int) => {
                problem.help("`int(...)` drops the fraction, `round(...)` goes to the nearest whole number")
            }
            None => self.way_out(problem, found, self.out.known.sure(wanted)),
        });
    }

    /// Says how an object becomes a dictionary, if its class has that.
    pub(crate) fn way_out(&self, problem: Diagnostic, found: Ty, wanted: Ty) -> Diagnostic {
        if matches!(wanted, Ty::Dict(_)) && self.is_dict_in_python(found) {
            problem.help("`dict(...)` around it makes one")
        } else {
            problem
        }
    }

    /// Whether this is what `map`, `filter` or a `key` gives to its function.
    fn is_each_item(&self, id: ExprId) -> bool {
        matches!(self.tree[id], Expr::Name(sym) if self.tree.symbols.name(sym) == EACH_ITEM)
    }

    /// Explains why a function doesn't see a variable that something around it sets.
    #[cold]
    pub(crate) fn set_outside(&self, name: Name, problem: Diagnostic) -> Diagnostic {
        let Some(function) = self.current else { return problem };
        let (tree, text) = (self.tree, self.tree.name(name));
        let outer = |&function: &u32| tree.functions[function as usize].inner.and_then(|inner| inner.outer);
        let sets = |function: &u32| {
            let code = &tree.functions[*function as usize];
            let body = &tree.stmts[code.body.0.0 as usize..code.body.1.0 as usize];
            let mut kinds = body.iter().filter_map(|stmt| stmt.kind.sets());
            tree.params(code).iter().any(|param| param.name.sym == name.sym) || kinds.any(|s| s.0.sym == name.sym)
        };
        let owner = std::iter::successors(outer(&function), outer).find(sets);
        let (word, whose) = match owner {
            Some(owner) => ("nonlocal", format!("the one of `{}`", tree.name(tree.functions[owner as usize].name))),
            None if self.out.module.iter().any(|v| v.sym == name.sym) => ("global", "the one of the module".into()),
            None => return problem,
        };
        let title = format!("`{word} {text}` at the start of this function makes it {whose}");
        problem.note(format!("setting `{text}` anywhere in a function gives it a variable of its own")).help(title)
    }

    /// A line before the statement that says that a value is there. Only where it can't change what
    /// a program does that works.
    pub(crate) fn assertion(&self, id: ExprId) -> Option<(Span, String)> {
        let (span, text) = (self.tree.span(id), self.source.padded());
        if self.source.examples() == Some(self.source.file_of(span.lo)) {
            return None;
        }
        let whole = self.tree.stmt_spans.iter().filter(|whole| whole.lo <= span.lo && span.hi <= whole.hi);
        let whole = *whole.min_by_key(|whole| whole.hi - whole.lo)?;
        let start = text[..whole.lo as usize].rfind('\n').map_or(0, |at| at + 1);
        let indent = &text[start..whole.lo as usize];
        let (before, after) = (&text[whole.lo as usize..span.lo as usize], &text[span.hi as usize..whole.hi as usize]);
        let words = |text: &'static str| move |word: &str| text.split(' ').any(|other| other == word);
        let is_header = before.split(' ').next().is_some_and(words("if for with"));
        // What is inside of the block is another statement.
        let after = if is_header { after.split('\n').next().unwrap_or_default() } else { after };
        // The value might not be needed each time, or only be there once something else is done.
        let mut others = before.split(|c: char| !c.is_alphanumeric()).skip(is_header.into());
        let is_maybe = others.any(words("and or if else for lambda elif while except finally case"))
            || before.contains([')', ':'])
            || after.split(|c: char| !c.is_alphanumeric()).any(words("if for"))
            || after.split_once(" = ").is_some_and(|(_, value)| value.contains('('));
        let path = self.source.snippet(span);
        let is_first = indent.trim().is_empty() && !is_maybe;
        is_first.then(|| (Span::new(start as u32, start as u32), format!("{indent}assert {path} is not None\n")))
    }

    /// An edit that makes a list of a generator.
    pub(crate) fn listed_items(&self, id: ExprId) -> Vec<(Span, String)> {
        let span = self.tree.span(id);
        let text = self.source.snippet(span);
        if !matches!(self.tree[id], Expr::Comprehension { gives: Gives::Each(Way::Generator), .. }) {
            return vec![(span.before(), "list(".into()), (span.after(), ")".into())];
        }
        let mut open = 0;
        let mut closed = text.bytes().enumerate().filter(|&(_, byte)| {
            open += (byte == b'(') as i32 - (byte == b')') as i32;
            byte == b')' && open == 0
        });
        // A bracket in a string would mislead this.
        if text.contains(['"', '\'']) && text.starts_with('(') {
            return vec![];
        }
        if closed.next().is_some_and(|(at, _)| at + 1 == text.len()) && text.starts_with('(') {
            let ends = [(span.lo, "["), (span.hi - 1, "]")];
            return ends.map(|(at, new)| (Span::new(at, at + 1), new.into())).to_vec();
        }
        vec![(span.before(), "[".into()), (span.after(), "]".into())]
    }

    /// An edit for `sorted(names.items())`: the keys are all different, so they decide the order.
    pub(crate) fn sorted_by_key(&self, id: ExprId) -> Option<Vec<(Span, String)>> {
        let Expr::Call { args, .. } = self.tree[id] else { return None };
        let &[Arg { value, .. }, ref rest @ ..] = &self.tree.args[args.range()] else { return None };
        let Expr::Method { name, args } = self.tree[value] else { return None };
        let object = self.tree.args[args.range()].first()?.value;
        let is_dict = matches!(self.out.types[object.index()], Ty::Dict(_));
        let is_items = is_dict && self.tree.symbols.name(name) == "items" && rest.is_empty();
        is_items.then(|| vec![(self.tree.span(value).after(), ", key=lambda item: item[0]".into())])
    }

    /// Whether the plain tuple of a `NamedTuple` has this type.
    fn is_plain_of(&self, named: Ty, wanted: Ty) -> bool {
        let (known, plain) = (&self.out.known, self.plain_type(named));
        plain == wanted
            || known.is_tuple(wanted) && known.same_parts(plain).is_some_and(|p| known.item(wanted) == Some(p))
    }

    /// An edit that asks a value for something: `value.name`.
    fn with_after(&self, id: ExprId, what: &str) -> Vec<(Span, String)> {
        let span = self.tree.span(id);
        match self.tree[id] {
            Expr::Name(_)
            | Expr::Str(_)
            | Expr::Join(_)
            | Expr::Bytes(_)
            | Expr::Call { .. }
            | Expr::Method { .. }
            | Expr::Attribute { .. }
            | Expr::Item { .. } => vec![(span.after(), what.into())],
            _ => vec![(span.before(), "(".into()), (span.after(), format!("){what}"))],
        }
    }

    /// An edit that makes bytes of a text or of numbers, or the other way round. It is what
    /// somebody probably wants, but it isn't the same value.
    pub(crate) fn conversion_of_bytes(&self, id: ExprId, from: Ty, to: Ty) -> Option<Vec<(Span, String)>> {
        let (known, span) = (&self.out.known, self.tree.span(id));
        let around = |name: &str| vec![(span.before(), format!("{name}(")), (span.after(), ")".into())];
        let text = self.source.snippet(span);
        // A place for `bytes | bytearray` mostly gets the first of them.
        let is_wide = matches!(to, Ty::Union(_)) && known.choices(to).iter().all(|&ty| known.has_bytes(ty));
        let to = if is_wide { known.choices(to)[0] } else { to };
        match (from, to) {
            _ if text.contains('\n') => None,
            (Ty::Str, _) if known.kind(to) == Some(Kind::Bytes) => Some(match text.starts_with(['"', '\'']) {
                true if text.is_ascii() => vec![(span.before(), "b".into())],
                _ => self.with_after(id, ".encode()"),
            }),
            (_, Ty::Str) if known.has_bytes(from) => Some(self.with_after(id, ".decode()")),
            _ if known.is_view(from) => (known.kind(to) == Some(Kind::Bytes)).then(|| around("bytes")),
            _ if known.has_bytes(to) && known.item(from) == Some(Ty::Int) => Some(around(&known.name(to))),
            _ if known.has_bytes(from) && known.kind(to) == Some(Kind::List) => {
                (known.item(to) == Some(Ty::Int)).then(|| around("list"))
            }
            _ => None,
        }
    }

    /// What makes one of a `set` and a `frozenset` of the other one, and the type of the items.
    fn frozen(&self, from: Ty, to: Ty) -> Option<(&'static str, Ty)> {
        let known = &self.out.known;
        let item = |ty: Ty| {
            let Ty::Class(class) = ty else { return None };
            let Class { name, fields, .. } = &known.classes[class as usize];
            let is_it = self.tree.name(*name) == "frozenset" && self.source.is_built_in(self.tree.name_span(*name));
            // The first attribute is the set.
            known.item(fields.first().filter(|_| is_it)?.ty?)
        };
        match (known.kind(from), known.kind(to)) {
            (Some(Kind::Set), _) => Some(("frozenset", item(to)?)),
            (_, Some(Kind::Set)) => Some(("set", item(from)?)),
            _ => None,
        }
    }

    /// An edit that turns a value into the wanted type without changing what it means.
    pub(crate) fn conversion(&self, id: ExprId, from: Ty, to: Ty) -> Option<Vec<(Span, String)>> {
        let span = self.tree.span(id);
        let text = self.source.snippet(span);
        if text.contains('\n') {
            return None;
        }
        match (from, to) {
            (Ty::Int, Ty::Float) if text.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit()) => {
                Some(vec![(span.after(), ".0".into())])
            }
            (Ty::Int | Ty::Bool, Ty::Float) | (Ty::Bool, Ty::Int) | (Ty::Int | Ty::Float, Ty::Bool) => {
                Some(vec![(span.before(), format!("{}(", self.out.known.name(to))), (span.after(), ")".into())])
            }
            (Ty::Class(_), _) if self.is_named_tuple(from) => {
                self.is_plain_of(from, to).then(|| vec![(span.before(), "tuple(".into()), (span.after(), ")".into())])
            }
            // The value of a member.
            (Ty::Class(class), _)
                if self.tree.classes[class as usize].is_enum()
                    && self.out.known.classes[class as usize].method(Sym::VALUE).is_some_and(|function| {
                        self.out.signatures[function as usize].returns.is_some_and(|ty| self.out.known.fits(ty, to))
                    }) =>
            {
                Some(self.with_after(id, ".value"))
            }
            _ if let Some((name, item)) = self.frozen(from, to) => {
                let known = &self.out.known;
                let is_right = [known.item(from), known.item(to)].contains(&Some(item));
                is_right.then(|| vec![(span.before(), format!("{name}(")), (span.after(), ")".into())])
            }
            // `*args` is a tuple too.
            _ if self.out.known.is_tuple(from) != self.out.known.is_tuple(to) => {
                let known = &self.out.known;
                let item = known.item(from).or_else(|| known.same_parts(from))?;
                let is_right =
                    known.item(to) == Some(item) && [from, to].iter().all(|&ty| known.kind(ty) != Some(Kind::Dict));
                let name = match known.kind(to)? {
                    Kind::List => "list(",
                    Kind::Set => "set(",
                    _ => "tuple(",
                };
                is_right.then(|| vec![(span.before(), name.into()), (span.after(), ")".into())])
            }
            _ => None,
        }
    }
}
