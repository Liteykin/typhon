//! Which function each name of a file belongs to, and which variables of a function are set at some
//! place. `locals()` and the code in texts need that before the parser has read the function.

use crate::examples::{header_end, next_line};
use crate::texts::{Reader, bindings, closing, end_of_block, is_closing, is_opening, loops, starts_statement};
use crate::token::Kind;
use std::ops::Range;

/// A function, a `lambda` or a generator expression.
struct Owner<'a> {
    /// The code that runs in it. The first loop of a generator goes through something that is
    /// computed outside of it.
    code: Vec<Range<usize>>,
    params: Vec<usize>,
    is_function: bool,
    /// Its variables. The parameters come first.
    own: Vec<&'a str>,
}

impl Owner<'_> {
    fn has(&self, at: usize) -> bool {
        self.code.iter().any(|code| code.contains(&at))
    }
}

/// Everything with variables of its own in a file, the outer ones first.
pub struct Owners<'r, 'a> {
    reader: &'r Reader<'a>,
    all: Vec<Owner<'a>>,
}

impl<'r, 'a> Owners<'r, 'a> {
    pub fn new(reader: &'r Reader<'a>) -> Self {
        let mut found = Owners { reader, all: vec![] };
        for (at, word) in reader.words.iter().enumerate() {
            let owner = match word.kind {
                Kind::Def => found.function(at),
                Kind::Lambda => found.lambda(at),
                Kind::OpenParen => found.generator(at),
                _ => None,
            };
            found.all.extend(owner);
        }
        found
    }

    fn owner(&self, code: Range<usize>, rest: Option<Range<usize>>, params: Vec<usize>) -> Owner<'a> {
        let (reader, code) = (self.reader, Vec::from_iter([code].into_iter().chain(rest)));
        let mut own: Vec<&str> = params.iter().map(|&at| reader.text(at)).collect();
        for part in &code {
            let others: Vec<&str> =
                [Kind::Global, Kind::Nonlocal].iter().flat_map(|&kind| self.said(part, kind)).collect();
            let set = bindings(&reader.words, part.clone()).into_iter().map(|binding| reader.text(binding.name));
            own.extend(set.filter(|name| !others.contains(name)));
        }
        Owner { code, params, own, is_function: false }
    }

    fn function(&self, at: usize) -> Option<Owner<'a>> {
        let words = &self.reader.words;
        let mut open = at + 2;
        if self.reader.kind(open) == Some(Kind::OpenBracket) {
            open = closing(words, open) + 1;
        }
        let body = header_end(words, at);
        let params = self.params(self.reader.arguments(open));
        Some(Owner { is_function: true, ..self.owner(body..end_of_block(words, body), None, params) })
    }

    fn lambda(&self, at: usize) -> Option<Owner<'a>> {
        let words = &self.reader.words;
        let colon = self.next_at_level(at + 1, &[Kind::Colon])?;
        let ends = [Kind::Comma, Kind::Newline, Kind::Semicolon, Kind::Colon, Kind::For, Kind::If];
        let end = self.next_at_level(colon + 1, &ends[..4]).unwrap_or(words.len());
        let (mut params, mut start) = (vec![], at + 1);
        while start < colon {
            let end = self.next_at_level(start, &[Kind::Comma, Kind::Colon])?;
            params.push(start..end);
            start = end + 1;
        }
        let params = self.params(params.into_iter().filter(|param| !param.is_empty()).collect());
        Some(self.owner(colon + 1..end, None, params))
    }

    /// `(x + n for x in xs if x > n)`
    fn generator(&self, open: usize) -> Option<Owner<'a>> {
        let first = self.next_at_level(open + 1, &[Kind::For, Kind::Comma])?;
        if self.reader.kind(first) != Some(Kind::For) {
            return None;
        }
        let end = closing(&self.reader.words, open);
        let inside = self.next_at_level(first, &[Kind::In])?;
        let rest = self.next_at_level(inside, &[Kind::For, Kind::If]).unwrap_or(end);
        let mut targets = vec![];
        let mut start = Some(first);
        while let Some(at) = start.filter(|&at| at < end) {
            let to = self.next_at_level(at, &[Kind::In])?;
            targets.extend((at..to).filter(|&at| self.reader.kind(at) == Some(Kind::Name)));
            start = self.next_at_level(to, &[Kind::For]);
        }
        Some(self.owner(open + 1..first, Some(rest..end), targets))
    }

    /// The next word of one of these kinds that isn't inside of further brackets.
    fn next_at_level(&self, from: usize, kinds: &[Kind]) -> Option<usize> {
        let mut depth = 0;
        for (at, word) in self.reader.words.iter().enumerate().skip(from) {
            if depth == 0 && kinds.contains(&word.kind) {
                return Some(at);
            }
            depth += is_opening(word.kind) as i32 - is_closing(word.kind) as i32;
            if depth < 0 {
                return None;
            }
        }
        None
    }

    /// The names of some parameters, in the order in which Python keeps them.
    fn params(&self, all: Vec<Range<usize>>) -> Vec<usize> {
        let (mut plain, mut named, mut rest, mut others, mut needs_name) = (vec![], vec![], None, None, false);
        for words in all {
            match self.reader.kind(words.start) {
                Some(Kind::Star) => {
                    needs_name = true;
                    rest = rest.or((words.len() > 1).then_some(words.start + 1));
                }
                Some(Kind::StarStar) => others = Some(words.start + 1),
                Some(Kind::Name) if needs_name => named.push(words.start),
                Some(Kind::Name) => plain.push(words.start),
                _ => {}
            }
        }
        plain.into_iter().chain(named).chain(rest).chain(others).collect()
    }

    fn said(&self, body: &Range<usize>, what: Kind) -> Vec<&'a str> {
        let words = &self.reader.words;
        let lines = body.clone().filter(|&at| words[at].kind == what);
        lines.flat_map(|at| at + 1..next_line(words, at)).map(|at| self.reader.text(at)).collect()
    }

    /// Whether a word is the name of a variable, and not of an attribute or an argument.
    fn is_variable(&self, at: usize) -> bool {
        let kind = |at: usize| self.reader.kind(at);
        let is_part = at > 0 && kind(at - 1) == Some(Kind::Dot);
        let is_argument = kind(at + 1) == Some(Kind::Assign) && !starts_statement(&self.reader.words, at);
        kind(at) == Some(Kind::Name) && !is_part && !is_argument
    }

    /// What is around a place, the innermost first.
    fn around(&self, at: usize) -> impl Iterator<Item = usize> {
        (0..self.all.len()).rev().filter(move |&index| self.all[index].has(at))
    }

    /// The innermost function around a place.
    pub fn function_at(&self, at: usize) -> Option<usize> {
        self.around(at).next()
    }

    /// What a variable belongs to. `None` stands for the module.
    fn owner_of(&self, at: usize) -> Option<usize> {
        self.around(at).find(|&index| self.all[index].own.contains(&self.reader.text(at)))
    }

    /// The variables of a function.
    pub fn variables(&self, function: usize) -> &[&'a str] {
        &self.all[function].own
    }

    /// Whether one of the functions around a place has this variable.
    pub fn has_own(&self, at: usize, name: &str) -> bool {
        self.around(at).any(|index| self.all[index].own.contains(&name))
    }

    /// Whether a place is directly in the code of a function, and not in a part of an expression
    /// that has variables of its own.
    pub fn is_plain(&self, at: usize) -> bool {
        let words = &self.reader.words;
        let is_inside = |open: usize| {
            let first = self.next_at_level(open + 1, &[Kind::For])?;
            let from = self.next_at_level(first, &[Kind::In])?;
            let end = closing(words, open);
            // What the first loop goes through is computed before.
            let to = self.next_at_level(from, &[Kind::For, Kind::If]).unwrap_or(end);
            Some((open..end).contains(&at) && !(from..to).contains(&at))
        };
        let brackets = (self.statement(at)..at).filter(|&at| is_opening(words[at].kind));
        let is_function = self.function_at(at).is_some_and(|index| self.all[index].is_function);
        is_function && !brackets.filter_map(is_inside).any(|is_inside| is_inside)
    }

    /// The variables of the module that an inner function uses, by their words.
    pub fn used_inside(&self) -> impl Iterator<Item = usize> {
        let is_it =
            |&at: &usize| self.is_variable(at) && self.around(at).next().is_some() && self.owner_of(at).is_none();
        (0..self.reader.words.len()).filter(is_it)
    }

    /// The variables that `locals()` has at a place, in its order. If nobody can say whether one of
    /// them is set there, it is that one.
    ///
    /// Python numbers them in the order in which it compiles their first use, and puts those that
    /// an inner function also uses after them, in the order of the alphabet. Those of outer
    /// functions come last.
    pub fn locals(&self, at: usize) -> Result<Vec<usize>, usize> {
        let (reader, Some(index)) = (self.reader, self.function_at(at)) else { return Ok(vec![]) };
        let function = &self.all[index];
        let body = function.code[0].clone();
        let mut found: Vec<usize> = vec![];
        let set: Vec<usize> = bindings(&reader.words, body.clone()).into_iter().map(|binding| binding.name).collect();
        for &name in &set {
            let is_same = |&other: &usize| reader.text(other) == reader.text(name);
            if found.iter().chain(&function.params).any(is_same) || !function.own.contains(&reader.text(name)) {
                continue;
            }
            let all: Vec<usize> = set.iter().copied().filter(|other| is_same(other)).collect();
            if all.iter().any(|&name| reader.kind(name - 1) == Some(Kind::Del)) {
                return Err(name);
            }
            // A comprehension can use the same variable before the function does.
            let first =
                body.clone().find(|at| self.is_variable(*at) && is_same(at) && self.owner_of(*at) == Some(index));
            match all.iter().any(|&name| self.reach(name, &body).contains(&at)) {
                true if first.is_some_and(|first| first < name) => return Err(name),
                true => found.push(name),
                false if all.iter().any(|&name| self.may_come_before(name, at)) => return Err(name),
                false => {}
            }
        }
        let is_shared = |name: &usize| {
            let is_same = |&at: &usize| reader.text(at) == reader.text(*name) && self.is_variable(at);
            let mut all = body.clone().filter(is_same);
            all.any(|at| self.owner_of(at) == Some(index) && self.function_at(at) != Some(index))
        };
        let (mut shared, mut own): (Vec<usize>, Vec<usize>) = found.into_iter().partition(is_shared);
        // The value of an assignment is computed before its target.
        own.sort_by_key(|&name| (self.statement(name), reader.kind(name + 1) != Some(Kind::Walrus), name));
        shared.sort_by_key(|&name| reader.text(name));
        let is_outer = |&at: &usize| self.is_variable(at) && self.owner_of(at).is_some_and(|owner| owner < index);
        let mut outer: Vec<usize> = body.filter(is_outer).collect();
        outer.sort_by_key(|&name| reader.text(name));
        outer.dedup_by_key(|name| reader.text(*name));
        Ok(function.params.iter().copied().chain(own).chain(shared).chain(outer).collect())
    }

    /// Where the statement around a word starts.
    fn statement(&self, at: usize) -> usize {
        (0..=at).rev().find(|&at| starts_statement(&self.reader.words, at)).unwrap_or(0)
    }

    /// Where a variable is certainly set after it got a value here.
    fn reach(&self, name: usize, body: &Range<usize>) -> Range<usize> {
        let words = &self.reader.words;
        let start = self.statement(name);
        let end = match words[start].kind {
            Kind::For | Kind::Except => end_of_block(words, header_end(words, start)),
            // What comes after a `:` in the same line belongs to that.
            _ if start > body.start && words[start - 1].kind == Kind::Colon => next_line(words, name),
            _ => self.end_of_block_around(start, body),
        };
        name + 1..end
    }

    /// Where the innermost block around a statement ends, apart from a `with`, which always runs.
    fn end_of_block_around(&self, at: usize, body: &Range<usize>) -> usize {
        let words = &self.reader.words;
        let mut depth = 0;
        for start in (body.start..at).rev() {
            match words[start].kind {
                Kind::Dedent => depth += 1,
                Kind::Indent if depth > 0 => depth -= 1,
                Kind::Indent if start < body.start + 2 => break,
                Kind::Indent => {
                    let header = self.statement(start - 2);
                    let is_with = words[header].kind == Kind::With;
                    return if is_with {
                        self.end_of_block_around(header, body)
                    } else {
                        end_of_block(words, start - 1)
                    };
                }
                _ => {}
            }
        }
        body.end
    }

    /// Whether a value can be set before a place is reached: it is there, or in a loop around it.
    fn may_come_before(&self, name: usize, at: usize) -> bool {
        name < at || loops(&self.reader.words).iter().any(|body| body.contains(&at) && body.contains(&name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use typhon_base::Source;

    /// What `locals()` has in the only place where a program calls it.
    fn locals(program: &str) -> Result<String, String> {
        let source = Source::new("main.py", program.to_string());
        let reader = Reader::new(&source, Source::MAIN).unwrap();
        let at = (0..reader.words.len()).find(|&at| reader.text(at) == "locals").unwrap();
        let text = |at: usize| reader.text(at).to_string();
        let found = Owners::new(&reader).locals(at).map_err(text)?;
        Ok(found.into_iter().map(text).collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn variables_come_in_the_order_of_python() {
        for (program, wanted) in [
            ("def f(a: int, *b: int, c: Foo = d, **e: int) -> Foo:\n  x = 1\n  locals()\n  y = 1\n", "a c b e x"),
            ("def f(a):\n  y = 1\n  z = 2\n  def g(): return y\n  x = 3\n  locals()\n", "a z g x y"),
            ("def f():\n  n = 1\n  def g(p):\n    t = n\n    locals()\n", "p t n"),
            ("def f():\n  y = (x := 1)\n  z = [q for q in y]\n  locals()\n", "x y z"),
            ("def f(xs):\n  for i, j in xs:\n    w = i\n    locals()\n", "xs i j w"),
            ("def f(p):\n  with open(p) as g:\n    n = 1\n  locals()\n", "p g n"),
            ("def f(n):\n  y = lambda y, k=n: y\n  z = sum(n for n in y)\n  locals()\n", "n y z"),
            ("def f(n):\n  global k\n  k = 1\n  locals()\n", "n"),
        ] {
            assert_eq!(locals(program).as_deref(), Ok(wanted), "{program}");
        }
    }

    #[test]
    fn variables_that_may_be_missing_are_named() {
        for (program, wanted) in [
            ("def f(a):\n  if a: x = 1\n  locals()\n", "x"),
            ("def f(a):\n  if a:\n    x = 1\n  locals()\n", "x"),
            ("def f(a):\n  for x in a: pass\n  locals()\n", "x"),
            ("def f(a):\n  while a:\n    locals()\n    x = 1\n", "x"),
            ("def f(a):\n  x = 1\n  del x\n  locals()\n", "x"),
        ] {
            assert_eq!(locals(program), Err(wanted.to_string()), "{program}");
        }
    }
}
