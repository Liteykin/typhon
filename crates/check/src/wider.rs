//! Finds the declarations that are too narrow for the numbers that arrive there.
//!
//! For type checkers of Python, an `int` can go wherever a `float` is declared. The value stays
//! an `int` then, and Python prints it as one. Typhon wants a declaration to say what is really
//! there, so `typhon check --fix` turns that `float` into `int | float`.

use crate::clues::{Found, What};
use crate::walk::{Checker, Outcome};
use crate::{Member, Ty, Use};
use typhon_base::{Source, Span};
use typhon_syntax::{Expr, ExprId, StmtKind, Tree};

/// A part of a type as it is written.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Part<'t> {
    Numbers { int: bool, float: bool },
    Other(&'t str),
}

const BOTH: Part = Part::Numbers { int: true, float: true };

/// The parts of a type, and where each is in the text.
fn parts(text: &str) -> Vec<(Part<'_>, usize, usize)> {
    let is_word = |c: char| c == '_' || c == '.' || c.is_alphanumeric();
    let mut words: Vec<(&str, usize)> = vec![];
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let word = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        let length = if word > 0 { word } else { rest.chars().next().map_or(1, char::len_utf8) };
        if !rest.starts_with(char::is_whitespace) {
            words.push((&rest[..length], at));
        }
        at += length;
    }
    let mut all: Vec<(Part, usize, usize)> = vec![];
    for (index, &(word, at)) in words.iter().enumerate() {
        let is_number = |word: &str| matches!(word, "int" | "float");
        let follows = index > 1 && words[index - 1].0 == "|" && is_number(words[index - 2].0);
        match all.last_mut() {
            Some((Part::Numbers { int, float }, _, end)) if is_number(word) && follows => {
                (*int, *float, *end) = (*int || word == "int", *float || word == "float", at + word.len());
            }
            Some((Part::Numbers { .. }, ..)) if word == "|" && words.get(index + 1).is_some_and(|w| is_number(w.0)) => {
            }
            _ if is_number(word) => {
                all.push((Part::Numbers { int: word == "int", float: word == "float" }, at, at + word.len()));
            }
            _ => all.push((Part::Other(word), at, at + word.len())),
        }
    }
    all
}

/// Which numbers of two types have to be both, if nothing else is different and no `float`
/// arrives where only an `int` belongs.
fn wider(found: &str, wanted: &str) -> Option<Vec<bool>> {
    let (found, wanted) = (parts(found), parts(wanted));
    let is_wider = |(found, wanted): (&Part, &Part)| match (*found, *wanted) {
        _ if found == wanted => Some(false),
        (_, Part::Numbers { int: true, float: false }) => None,
        (Part::Numbers { .. }, Part::Numbers { .. }) => Some(true),
        _ => None,
    };
    let pairs = found.iter().map(|part| &part.0).zip(wanted.iter().map(|part| &part.0));
    (found.len() == wanted.len()).then(|| pairs.map(is_wider).collect()).flatten()
}

/// The same type with both numbers in these places, or wherever there is only a `float`.
fn with_both(text: &str, places: Option<&[bool]>) -> Option<String> {
    let all = parts(text);
    let places = places.filter(|places| places.len() == all.len());
    let is_both = |index: usize, part: Part| match places {
        Some(places) => places[index] && part != BOTH,
        None => part == Part::Numbers { int: false, float: true },
    };
    let mut out = text.to_string();
    let mut is_new = false;
    for (index, &(part, start, end)) in all.iter().enumerate().rev() {
        if matches!(part, Part::Numbers { .. }) && is_both(index, part) {
            out.replace_range(start..end, "int | float");
            is_new = true;
        }
    }
    is_new.then_some(out)
}

/// Something that has a type in the text, or could have one.
struct Declared {
    what: What,
    name: Span,
    written: Option<ExprId>,
    known: Option<Ty>,
}

impl Checker<'_, '_> {
    /// Notes what has to be wider, so that a value fits a place that only has other numbers.
    #[cold]
    pub(crate) fn note_wider(
        &mut self,
        id: Option<ExprId>,
        span: Span,
        (found, wanted): (Ty, Ty),
        because: Option<Span>,
    ) {
        if self.widened.is_none() || !self.given.is_empty() {
            return;
        }
        let known = &self.out.known;
        let sure = if known.sure(found) == found { known.sure(wanted) } else { wanted };
        let (from, to) = (known.name(found), known.name(sure));
        let is_int = known.numbers_in(found).is_some_and(|all| all.contains(&Ty::Int));
        let choices = known.choices(sure);
        let places = if is_int && choices.contains(&Ty::Float) && !choices.contains(&Ty::Int) {
            None
        } else {
            let Some(places) = wider(&from, &to) else { return };
            Some(places)
        };
        let declared = because.and_then(|span| self.declared_at(span)).or_else(|| self.object_with(id?));
        declared.into_iter().for_each(|place| self.make_wider(place, places.as_deref(), span));
        // What is there already has to be the same kind of list as its new place.
        if places.is_some()
            && let Some(source) = id.and_then(|id| self.declaration_of(id))
        {
            self.make_wider(source, places.as_deref(), span);
        }
    }

    fn make_wider(&mut self, place: Declared, places: Option<&[bool]>, because: Span) {
        if self.source.is_built_in(place.name) {
            return;
        }
        let known = &self.out.known;
        let Declared { what, name, written, .. } = place;
        let (at, text, line) = if let Some(written) = written {
            let span = self.tree.span(written);
            let Some(text) = with_both(self.source.snippet(span), places) else { return };
            (span, text, None)
        } else {
            let Some(text) = place.known.and_then(|ty| with_both(&known.name(ty), places)) else { return };
            let Some((at, line)) = self.declaration(name, &text) else { return };
            (at, text, Some(line))
        };
        let mut classes = vec![];
        place.known.into_iter().for_each(|ty| known.classes_in(ty, &mut classes));
        let class = |class: u16| {
            let class = &known.classes[class as usize];
            (class.text.split('[').next().unwrap_or_default().to_string(), self.source.file_of(class.name.at))
        };
        let classes = if written.is_some() { vec![] } else { classes.into_iter().map(class).collect() };
        let found = Found {
            what,
            name,
            at,
            is_there: written.is_some(),
            ty: text,
            classes,
            is_guess: false,
            line,
            because: Some(because),
            sides: vec![],
        };
        let all = self.widened.as_mut().expect("the caller asked for this");
        if all.iter().all(|other| other.at != found.at || other.name != found.name) {
            all.push(found);
        }
    }

    /// The declaration with this name or this type.
    fn declared_at(&self, span: Span) -> Option<Declared> {
        let tree = self.tree;
        let is_it = |name: Span, ty: Option<ExprId>| name == span || ty.is_some_and(|ty| tree.span(ty) == span);
        for function in &tree.functions {
            let name = tree.name_span(function.name);
            if is_it(name, function.returns) {
                return Some(Declared { what: What::Result, name, written: function.returns, known: None });
            }
        }
        for param in &tree.params {
            let name = tree.name_span(param.name);
            if is_it(name, param.ty) {
                return Some(Declared { what: What::Parameter, name, written: param.ty, known: None });
            }
        }
        for class in &self.out.known.classes {
            for field in &class.fields {
                let name = tree.name_span(field.name);
                if is_it(name, field.declared) {
                    return Some(Declared { what: What::Attribute, name, written: field.declared, known: field.ty });
                }
            }
        }
        let what = What::Variable;
        tree.stmts.iter().find_map(|stmt| match stmt.kind {
            StmtKind::Declare { target, ty, .. } if is_it(tree.name_span(target), Some(ty)) => {
                Some(Declared { what, name: tree.name_span(target), written: Some(ty), known: None })
            }
            _ => None,
        })
    }

    /// Where what an expression gives has its type from.
    fn declaration_of(&self, id: ExprId) -> Option<Declared> {
        let tree = self.tree;
        let result = |function: u32| self.declared_at(tree.name_span(tree.functions[function as usize].name));
        match tree[id] {
            Expr::Name(sym) => {
                let variable = match self.locals.resolve(&self.out.scope, sym) {
                    Use::Local(number) => &self.variables[number as usize],
                    Use::Global(number) if self.current.is_none() => &self.variables[number as usize],
                    Use::Global(number) => &self.out.module[number as usize],
                    _ => return None,
                };
                let name = tree.name_span(variable.name());
                let known = variable.ty;
                self.declared_at(name).or(Some(Declared { what: What::Variable, name, written: None, known }))
            }
            Expr::Attribute { object, name } => {
                let Ty::Class(class) = self.out.types[object.index()] else { return None };
                let field =
                    self.out.known.classes[class as usize].fields.iter().find(|field| field.name.sym == name)?;
                self.declared_at(tree.name_span(field.name))
            }
            Expr::Item { object, .. } => self.declaration_of(object),
            Expr::Call { callee, .. } => match self.locals.resolve(&self.out.scope, callee) {
                Use::Function(function) => result(function),
                _ => None,
            },
            Expr::Method { name, args } => {
                let object = tree.args[args.start as usize].value;
                let Ty::Class(class) = self.out.types[object.index()] else { return None };
                match self.out.known.classes[class as usize].member(name)? {
                    Member::Method(function) => result(function),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The object that gets a value with `xs.append(value)` or `xs[index] = value`.
    fn object_with(&self, id: ExprId) -> Option<Declared> {
        let (tree, span) = (self.tree, self.tree.span(id));
        let is_in = |other: ExprId| tree.span(other).lo <= span.lo && span.hi <= tree.span(other).hi;
        let end = tree.stmts.get(self.at.0 as usize + 1).map_or(tree.exprs.len(), |_| self.next.max(id.index() + 1));
        let around = (id.index()..tree.exprs.len().min(end + 64)).map(ExprId::new).find_map(|call| match tree[call] {
            Expr::Method { args, .. } if is_in(call) => {
                let (object, args) = tree.args[args.range()].split_first()?;
                args.iter().any(|arg| is_in(arg.value)).then_some(object.value)
            }
            _ => None,
        });
        let set = match tree[self.at].kind {
            StmtKind::Put { place, .. } | StmtKind::PutSame { place, .. } | StmtKind::Change { place, .. } => {
                Some(place)
            }
            _ => None,
        };
        self.declaration_of(around.or(set)?)
    }
}

/// Finds declarations that are too narrow for the numbers that arrive there.
pub fn too_narrow(source: &Source, tree: &mut Tree) -> Vec<Found> {
    let (mut known, mut lessons): (crate::Types, crate::lessons::Lessons) = Default::default();
    loop {
        let mut checker = Checker::new(source, tree);
        (checker.out.known, checker.lessons, checker.widened) = (known, lessons, Some(vec![]));
        let Outcome { checked, lessons: mut learned, widened, keeps, .. } = checker.run();
        if !learned.is_new {
            keeps.into_iter().for_each(|part| source.keep(part));
            return widened.unwrap_or_default();
        }
        learned.apply(tree);
        (known, lessons) = (checked.known.again(), learned);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numbers_get_wider() {
        let both = |found, wanted, text| with_both(text, Some(&wider(found, wanted)?));
        let show = |text: Option<String>| text.unwrap_or_default();
        assert_eq!(show(both("list[int]", "list[float]", "list[float]")), "list[int | float]");
        assert_eq!(show(both("dict[int, int]", "dict[int, float]", "dict[int, int]")), "dict[int, int | float]");
        assert_eq!(show(both("list[int]", "list[int | float]", "list[int | float]")), "");
        assert_eq!(show(both("list[float]", "list[int]", "list[int]")), "");
        assert_eq!(show(both("list[str]", "list[float]", "list[float]")), "");
        assert_eq!(
            show(with_both("tuple[float, int, float | None]", None)),
            "tuple[int | float, int, int | float | None]"
        );
        assert_eq!(show(with_both("list[ int|float ]", None)), "");
    }
}
