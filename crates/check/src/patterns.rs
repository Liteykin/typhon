//! Regular expressions that are written out. They are read here, so that mistakes in them are
//! found, and so that a match has the types of its groups.

use crate::narrow::What;
use crate::scope::Use;
use crate::walk::Checker;
use crate::{Ty, Types};
use std::collections::HashMap;
use std::rc::Rc;
use typhon_abi::pattern::{self, Pattern, Problem};
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Arg, BinaryOp, Expr, ExprId, Sym};

/// The patterns of a program, and where they are.
#[derive(Default)]
pub(crate) struct Patterns {
    /// The file of the library, if the program uses it.
    file: Option<usize>,
    /// Which of [`Lessons::patterns`](crate::lessons::Lessons) a text, a call or the value of a variable has to do with.
    of: HashMap<ExprId, u32>,
    /// How often the program sets a variable with each name, once somebody has asked.
    sets: Option<HashMap<Sym, u32>>,
}

/// A pattern that is written out, for the program.
pub struct Written {
    pub flags: u32,
    /// The flags with those that the pattern itself has.
    pub all_flags: u32,
    pub names: String,
    pub code: String,
    /// The function that makes the object for it.
    pub maker: u32,
}

/// What each group of a match is, unless the pattern isn't known.
type Groups = Option<Rc<Pattern>>;

impl Checker<'_, '_> {
    pub(crate) fn find_patterns(&mut self) {
        self.patterns.file = self.source.module("re").filter(|&file| Source::is_library(file));
    }

    fn is_of_patterns(&self, function: u32) -> bool {
        let is_here = |file: usize| self.source.file_of(self.tree.functions[function as usize].name.at) == file;
        self.patterns.file.is_some_and(is_here)
    }

    /// `re.Match[str]` is just a `Match`, because there are no patterns for bytes.
    pub(crate) fn is_of_text(&mut self, class: u16, types: ExprId) -> bool {
        let file = self.tree.classes[class as usize].file as usize;
        self.patterns.file == Some(file) && self.annotation(types, false) == Ty::Str
    }

    pub(crate) fn is_match(&self, id: ExprId) -> bool {
        let is_it = |class: &typhon_syntax::Class| {
            Some(class.file as usize) == self.patterns.file && self.tree.name(class.name) == "Match"
        };
        matches!(self.out.types[id.index()], Ty::Class(class) if is_it(&self.tree.classes[class as usize]))
    }

    /// Reads the first argument of `re.compile(...)` and the like if it is written out.
    pub(crate) fn read_pattern(&mut self, function: u32, args: &[Arg]) {
        let Some(Arg { value, name: None, .. }) = args.first().copied() else { return };
        let Expr::Str(text) = self.tree[value] else { return };
        let is_pattern = |name| self.tree.name(name) == "pattern";
        let code = &self.tree.functions[function as usize];
        if !self.is_of_patterns(function) || !self.tree.params(code).first().is_some_and(|param| is_pattern(param.name))
        {
            return;
        }
        let place = match self.tree.name(code.name) {
            "search" | "match" | "fullmatch" | "prefixmatch" | "findall" | "finditer" => 2,
            "split" => 3,
            "sub" | "subn" => 4,
            "compile" => 1,
            _ => return,
        };
        let is_named = |arg: &&Arg| arg.name.is_some_and(|name| self.tree.name(name) == "flags");
        let given = args.get(place).filter(|arg| arg.name.is_none()).or_else(|| args.iter().find(is_named));
        let Some(flags) = given.map_or(Some(0), |arg| self.flags_in(arg.value)) else { return };
        let known = self.lessons.patterns.iter().position(|known| (known.0, known.1) == (text, flags));
        let number = known.unwrap_or_else(|| {
            match pattern::read(&self.tree.texts[text as usize], flags) {
                Ok(pattern) => self.lessons.patterns.push((text, flags, Rc::new(pattern))),
                Err(problem) => return self.report_pattern(value, &problem),
            }
            self.lessons.patterns.len() - 1
        });
        let Some((.., pattern)) = self.lessons.patterns.get(number) else { return };
        let pattern = pattern.clone();
        let file = self.patterns.file;
        let here = |at: u32| Some(self.source.file_of(at)) == file;
        let functions = &self.tree.functions;
        let is_maker = |code: &typhon_syntax::Function| self.tree.name(code.name) == "_written" && here(code.name.at);
        let maker = functions.iter().position(is_maker).expect("the library has it") as u32;
        self.out.types[value.index()] = self.out.signatures[maker as usize].returns.unwrap_or(Ty::Unknown);
        self.note_call(value, maker);
        let (all_flags, names, code) = (pattern.flags, pattern.all_names(), pattern::pack(&pattern.code()));
        self.out.patterns.insert(value, Written { flags, all_flags, names, code, maker });
        self.patterns.of.insert(value, number as u32);
    }

    /// Reports what is wrong, and returns a place where there is no pattern.
    fn report_pattern(&mut self, id: ExprId, problem: &Problem) -> usize {
        let span = self.tree.span(id);
        let problem = match problem {
            Problem::Wrong(message, place) => {
                let span = place.and_then(|place| self.letter_in(id, place)).unwrap_or(span);
                Diagnostic::new("E0208", format!("`re` can't read this pattern: {message}"), span, "")
            }
            Problem::Later(what) => Diagnostic::unsupported(&format!("{what} is"), span),
            Problem::TooLarge => {
                Diagnostic::new("E0208", "`re` can't read this pattern: the repetition number is too large", span, "")
            }
        };
        self.report(problem);
        usize::MAX
    }

    /// Where a letter of a text stands in the code.
    fn letter_in(&self, id: ExprId, place: usize) -> Option<Span> {
        let Expr::Str(text) = self.tree[id] else { return None };
        let (span, value) = (self.tree.span(id), &self.tree.texts[text as usize]);
        let written = self.source.snippet(span);
        let start = written.find(['"', '\''])?;
        let is_raw = written[..start].contains(['r', 'R']);
        let quote = &written[start..=start];
        let size = if written[start..].starts_with(&quote.repeat(3)) { 3 } else { 1 };
        let inside = written.get(start + size..written.len() - size)?;
        let mut at = 0;
        let mut letters = value.chars();
        for _ in 0..place {
            let (letter, rest) = (letters.next()?, &inside[at..]);
            at += match rest.strip_prefix('\\') {
                Some(after) if !is_raw && !(letter == '\\' && !after.starts_with('\\')) => {
                    match after.chars().next()? {
                        'x' => 4,
                        'u' => 6,
                        'U' => 10,
                        '0'..='7' | 'N' | '\n' | '\r' => return None,
                        _ => 2,
                    }
                }
                _ if rest.starts_with(letter) => letter.len_utf8(),
                _ => return None,
            };
        }
        // Several texts next to each other don't have the same letters.
        let rest = inside.get(at..)?;
        let is_same = is_raw || letters.next().is_some_and(|letter| rest.starts_with(['\\', letter]));
        if !is_same || is_raw && rest != letters.as_str() {
            return None;
        }
        let lo = span.lo + (start + size + at) as u32;
        Some(Span::new(lo, lo + rest.chars().next().map_or(1, char::len_utf8) as u32))
    }

    /// `re.I | re.M`
    fn flags_in(&self, id: ExprId) -> Option<u32> {
        match self.tree[id] {
            Expr::Int(value) => u32::try_from(value).ok(),
            Expr::Binary(BinaryOp::Or, a, b) => Some(self.flags_in(a)? | self.flags_in(b)?),
            Expr::Name(sym) => {
                let Use::Global(number) = self.locals.resolve(&self.out.scope, sym) else { return None };
                let variable = &self.out.module.get(number as usize).or(self.variables.get(number as usize))?;
                if Some(self.source.file_of(variable.first)) != self.patterns.file {
                    return None;
                }
                Some(match self.tree.symbols.name(sym) {
                    "I" | "IGNORECASE" => pattern::IGNORECASE,
                    "L" | "LOCALE" => pattern::LOCALE,
                    "M" | "MULTILINE" => pattern::MULTILINE,
                    "S" | "DOTALL" => pattern::DOTALL,
                    "U" | "UNICODE" => pattern::UNICODE,
                    "X" | "VERBOSE" => pattern::VERBOSE,
                    "DEBUG" => pattern::DEBUG,
                    "A" | "ASCII" => pattern::ASCII,
                    "NOFLAG" => 0,
                    _ => return None,
                })
            }
            _ => None,
        }
    }

    /// Which pattern a value is, or is a match of.
    fn pattern_of(&mut self, id: ExprId) -> Option<u32> {
        self.patterns.file?;
        if let Some(&number) = self.patterns.of.get(&id) {
            return Some(number);
        }
        if let Some(number) = self.path(id).and_then(|path| self.pattern_at(path)) {
            return Some(number);
        }
        let Expr::Name(sym) = self.tree[id] else { return None };
        let Use::Global(number) = self.locals.resolve(&self.out.scope, sym) else { return None };
        let value = self.out.module.get(number as usize)?.value?;
        let number = self.patterns.of.get(&value).copied()?;
        let sets = self.patterns.sets.get_or_insert_with(|| {
            let mut sets = HashMap::new();
            let names = self.tree.stmts.iter().filter_map(|stmt| stmt.kind.sets());
            names.for_each(|(name, _)| *sets.entry(name.sym).or_default() += 1);
            sets
        });
        (sets.get(&sym) == Some(&1)).then_some(number)
    }

    /// Notes which pattern a call has to do with.
    pub(crate) fn note_pattern_call(&mut self, id: ExprId, function: u32) {
        if self.patterns.file.is_none() || !self.is_of_patterns(function) {
            return;
        }
        let (Expr::Call { args, .. } | Expr::Method { args, .. }) = self.tree[id] else { return };
        let args = &self.tree.args[args.range()];
        let Some(number) = args.first().and_then(|arg| self.pattern_of(arg.value)) else { return };
        match self.tree.name(self.tree.functions[function as usize].name) {
            "compile" | "search" | "match" | "fullmatch" | "prefixmatch" | "finditer" => {
                self.patterns.of.insert(id, number);
            }
            "sub" | "subn" => {
                for arg in args {
                    if let Expr::Closure { function, .. } = self.tree[arg.value]
                        && self.lessons.matches.insert(function, number) != Some(number)
                    {
                        self.lessons.is_new = true;
                    }
                }
            }
            _ => {}
        }
    }

    /// Notes that a variable got a pattern or a match, or goes over matches.
    pub(crate) fn note_pattern(&mut self, name: Sym, value: ExprId) {
        if self.patterns.file.is_some()
            && let Some(number) = self.pattern_of(value)
        {
            self.know_pattern(name, What::Fits(number));
        }
    }

    /// The same for the parameter of a `lambda` that `sub` calls.
    pub(crate) fn note_given_match(&mut self, function: u32) {
        if let Some(&number) = self.lessons.matches.get(&function)
            && let Some(param) = self.tree.params(&self.tree.functions[function as usize]).get(1)
        {
            self.know_pattern(param.name.sym, What::Fits(number));
        }
    }

    /// The type that a method of a match or a pattern gives here, which its pattern decides.
    pub(crate) fn type_of_groups(&mut self, id: ExprId, function: u32, args: &[Arg]) -> Option<Ty> {
        let span = self.tree.span(id);
        if self.patterns.file.is_none() || !self.is_of_patterns(function) || self.source.is_built_in(span) {
            return None;
        }
        let first = match self.tree[id] {
            Expr::Call { args, .. } | Expr::Method { args, .. } => self.tree.args[args.range()].first()?.value,
            _ => return None,
        };
        let number = self.pattern_of(first);
        let groups: Groups = number.map(|number| self.lessons.patterns[number as usize].2.clone());
        let count = groups.as_ref().map(|pattern| pattern.groups as usize);
        let name = self.tree.name(self.tree.functions[function as usize].name);
        let has_other = matches!(name, "groups" | "groupdict") && !args.is_empty();
        Some(match name {
            "group" if args.len() < 2 => match args.first() {
                Some(arg) => self.type_of_group(&groups, arg.value),
                None => Ty::Str,
            },
            "group" => {
                let types = args.iter().map(|arg| self.type_of_group(&groups, arg.value)).collect();
                self.out.known.tuple_of(types)
            }
            "groups" => {
                let Some(pattern) = groups.filter(|pattern| pattern.groups > 0) else {
                    let what = "asking for all groups where the pattern isn't known is";
                    let problem = Diagnostic::unsupported(what, span);
                    self.report(problem.help("take them one by one: `match.group(1)`"));
                    return Some(Ty::Unknown);
                };
                let types =
                    pattern.is_sure[1..].iter().map(|&is_sure| self.text_or_none(is_sure || has_other)).collect();
                self.out.known.tuple_of(types)
            }
            "groupdict" => {
                let is_sure = |pattern: &Rc<Pattern>| pattern.names.iter().all(|name| pattern.is_sure[name.1 as usize]);
                self.text_or_none(has_other || groups.as_ref().is_some_and(is_sure))
            }
            "findall" => match count {
                Some(count @ 2..) => self.out.known.tuple_of(vec![Ty::Str; count]),
                _ => Ty::Str,
            },
            "split" => self.text_or_none(groups.is_none_or(|pattern| pattern.is_sure.iter().all(|&is_sure| is_sure))),
            _ => return None,
        })
    }

    fn text_or_none(&mut self, is_sure: bool) -> Ty {
        if is_sure { Ty::Str } else { self.out.known.maybe(Ty::Str) }
    }

    fn type_of_group(&mut self, groups: &Groups, group: ExprId) -> Ty {
        let Some(pattern) = groups else {
            return self.text_or_none(self.tree.literal_int(group) == Some(0));
        };
        let number = match self.tree[group] {
            Expr::Str(text) => {
                let name = &self.tree.texts[text as usize];
                pattern.names.iter().find(|known| known.0 == **name).map(|known| known.1 as usize)
            }
            _ => match self.tree.literal_int(group) {
                Some(number) => usize::try_from(number).ok().filter(|&number| number <= pattern.groups as usize),
                None => return self.text_or_none(false),
            },
        };
        let Some(number) = number else {
            let title = "the pattern has no such group";
            let problem = Diagnostic::new("E0208", title, self.tree.span(group), "");
            self.report(match pattern.groups {
                0 => problem.help("a group is a part of the pattern between parentheses"),
                _ if pattern.names.is_empty() => problem.help(format!("the last one is {}", pattern.groups)),
                _ => {
                    let names: Vec<String> = pattern.names.iter().map(|name| format!("`{}`", name.0)).collect();
                    problem.help(format!("the groups with names are {}", names.join(", ")))
                }
            });
            return Ty::Unknown;
        };
        self.text_or_none(pattern.is_sure[number])
    }
}

impl Types {
    /// Whether each text that a match gives can be missing: `s` or `n`.
    pub fn form_of_groups(&self, ty: Ty) -> String {
        let one = |ty: &Ty| if *ty == Ty::Str { 's' } else { 'n' };
        self.parts(ty).map_or_else(|| one(&ty).into(), |parts| parts.iter().map(one).collect())
    }
}
