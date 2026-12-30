//! Finds the tests of classes that are based on `unittest.TestCase`, and writes the function that
//! `unittest.main()` calls to run them:
//!
//! ```python
//! def _unittest_tests(_unittest_run: _TestRun) -> None:
//!     _unittest_run.starts_class(TestShapes.setUpClass, "__main__.TestShapes")
//!     _unittest_run.test(TestShapes, TestShapes.test_area, "test_area", "__main__.TestShapes", "")
//!     _unittest_run.ends_class(TestShapes.tearDownClass, "__main__.TestShapes")
//! ```
//!
//! Python makes one object for each test and calls `setUp` right after that. So `setUp` is what
//! `__init__` is for other classes, and the same rules say which attributes there are.

use super::*;

/// What a test calls, and where that is.
struct Test {
    name: Sym,
    about: String,
}

impl<'a> Parser<'a> {
    /// Whether the objects of the class that starts here are tests. `first` is its first base.
    pub(super) fn is_for_tests(&mut self, first: Option<Name>) -> Result<bool> {
        let own = self.tree.classes.len() as u32;
        let more = self.tree.more_bases.iter().filter(|base| base.0 == own).map(|base| base.1);
        let bases: Vec<Name> = first.into_iter().chain(more).collect();
        let (mut is_test, mut others) = (false, vec![]);
        for base in bases {
            let place = self.tree.classes.iter().position(|class| class.name.sym == base.sym).map(|at| at as u32);
            if place.is_some_and(|place| self.tests.contains(&place)) || self.is_from(base.sym, "unittest", "TestCase")
            {
                is_test = true;
            } else {
                others.extend(place);
            }
        }
        if is_test {
            others.into_iter().try_for_each(|class| self.set_up_in(class))?;
        }
        Ok(is_test)
    }

    /// Starts again if a class that isn't a test has a `setUp`, or one of its bases. Now that a
    /// test has it as a base, that is what `__init__` is for others.
    fn set_up_in(&mut self, class: u32) -> Result<()> {
        for class in Bases::line(&self.tree, class) {
            let of = &self.tree.classes[class as usize];
            let mut methods = self.tree.functions[of.methods.0 as usize..of.methods.1 as usize].iter();
            let is_found = methods.any(|code| code.class == Some(class) && self.tree.name(code.name) == "setUp");
            if is_found && !Source::is_library(of.file as usize) {
                self.needs = Some(Need::SetUp(of.name.at));
                return fail("a test needs the `setUp` of this class", self.span(), "");
            }
        }
        Ok(())
    }

    /// The name that a method of such a class has for the compiler.
    pub(super) fn name_in_tests(&mut self, name: Name) -> Result<Name> {
        match self.tree.name(name) {
            "setUp" => Ok(Name { sym: Sym::DUNDER_INIT, ..name }),
            "__init__" => {
                let what = "a test class with an `__init__` of its own instead of `setUp` is";
                unsupported(what, self.tree.name_span(name))
            }
            "runTest" => unsupported("`runTest` is", self.tree.name_span(name)),
            _ => Ok(name),
        }
    }

    /// The same where `object.name(...)` calls it. Only `super().setUp()` is as in other classes.
    pub(super) fn method_in_tests(&mut self, object: ExprId, name: Sym) -> Result<Sym> {
        if self.tree.symbols.name(name) != "setUp" {
            return Ok(name);
        }
        match self.tree[object] {
            Expr::Call { callee, .. } if callee == Sym::of(Builtin::Super) => Ok(Sym::DUNDER_INIT),
            _ => unsupported("calling `setUp` again is", self.tree.span(object)),
        }
    }

    /// Writes the function, if the program runs its tests.
    pub(super) fn all_tests(&mut self) -> Result<()> {
        let library = self.source.module("unittest").filter(|&file| Source::is_library(file));
        let Some(library) = library.filter(|&file| self.files[file].is_read()) else { return Ok(()) };
        let class = self.of_library(library, "_TestRun");
        if !self.tree.classes.iter().any(|known| known.name.sym == class) {
            return Ok(());
        }
        let mut classes: Vec<(String, u32)> = vec![];
        for &number in &self.tests {
            let class = &self.tree.classes[number as usize];
            if class.file as usize == Source::MAIN {
                classes.push((self.tree.name(class.name).into(), number));
                continue;
            }
            let known = self.files[Source::MAIN].known.iter().filter(|known| *known.1 == class.name.sym);
            classes.extend(known.map(|(&name, _)| (self.tree.symbols.name(name).to_string(), number)));
        }
        classes.sort();
        classes.dedup_by_key(|class| class.1);
        for function in &self.tree.functions {
            let is_outside = function.class.is_none() && function.inner.is_none();
            let name = self.tree.name(function.name);
            if is_outside && ["setUpModule", "tearDownModule", "load_tests"].contains(&name) {
                return unsupported(&format!("`{name}` is"), self.tree.name_span(function.name));
            }
        }
        let at = classes.first().map_or(self.tok.lo, |class| self.tree.classes[class.1 as usize].name.at);
        let name = self.of_library(library, "_unittest_tests");
        let made = self.start_made(name, at);
        self.tree.tests = Some(made.number);
        let exprs = self.tree.exprs.len() as u32;
        let returns = self.add(Expr::NoneValue, at);
        let ty = self.add(Expr::Name(class), at);
        let run = Name { sym: self.tree.symbols.known("_unittest_run"), at };
        for (_, number) in classes {
            self.run_class(run.sym, number);
        }
        let run = Param { name: run, ty: Some(ty), default: None, given: Given::ByPlaceOrName };
        self.end_made(made, &[run], returns, exprs, None);
        Ok(())
    }

    /// The calls for one class.
    fn run_class(&mut self, run: Sym, number: u32) {
        let (class, file) = (self.tree.classes[number as usize].name, self.tree.classes[number as usize].file as usize);
        let mut tests = vec![];
        let (mut starts, mut ends) = (None, None);
        for function in self.methods_of_tests(number) {
            let code = &self.tree.functions[function as usize];
            match self.tree.name(code.name) {
                "setUpClass" => starts = starts.or(Some(code.name.sym)),
                "tearDownClass" => ends = ends.or(Some(code.name.sym)),
                text if text.starts_with("test") && !tests.iter().any(|test: &Test| test.name == code.name.sym) => {
                    tests.push(Test { name: code.name.sym, about: self.first_line_of_docs(code) });
                }
                _ => {}
            }
        }
        if tests.is_empty() {
            return;
        }
        tests.sort_by(|a, b| self.tree.symbols.name(a.name).cmp(self.tree.symbols.name(b.name)));
        let module = match file {
            Source::MAIN => "__main__",
            _ => &self.source.files()[file].module,
        };
        let owner = format!("{module}.{}", self.tree.name(class));
        self.tell_run(run, class, "starts_class", starts, &[&owner]);
        for Test { name, about } in tests {
            let text = self.tree.symbols.name(name).to_string();
            self.tell_run(run, class, "test", Some(name), &[&text, &owner, &about]);
        }
        self.tell_run(run, class, "ends_class", ends, &[&owner]);
    }

    /// Its methods and those of all its bases that somebody wrote for this program. What is
    /// replaced comes after what replaces it.
    pub(super) fn methods_of_tests(&self, number: u32) -> Vec<u32> {
        let mut found = vec![];
        for number in Bases::line(&self.tree, number) {
            let class = &self.tree.classes[number as usize];
            if !Source::is_library(class.file as usize) {
                let own = |&function: &u32| self.tree.functions[function as usize].class == Some(number);
                found.extend((class.methods.0..class.methods.1).filter(own));
            }
        }
        found
    }

    fn first_line_of_docs(&self, code: &Function) -> String {
        let StmtKind::Expr(value) = self.tree.stmts[code.body.0.0 as usize].kind else { return String::new() };
        let Expr::Str(text) = self.tree[value] else { return String::new() };
        self.tree.texts[text as usize].trim().split('\n').next().unwrap_or_default().trim().to_string()
    }

    /// `_unittest_run.what(Class.method, "text", ...)`, and the class itself comes first for a test.
    fn tell_run(&mut self, run: Sym, class: Name, what: &'static str, method: Option<Sym>, texts: &[&str]) {
        let Some(method) = method else { return };
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize] = Span::new(class.at, class.at);
        let object = self.add(Expr::Name(run), class.at);
        let mut values = vec![object];
        if what == "test" {
            values.push(self.add(Expr::Name(class.sym), class.at));
        }
        let object = self.add(Expr::Name(class.sym), class.at);
        values.push(self.add(Expr::Attribute { object, name: method }, class.at));
        for text in texts {
            self.tree.texts.push(text.to_string().into());
            values.push(self.add(Expr::Str(self.tree.texts.len() as u32 - 1), class.at));
        }
        let start = self.tree.args.len() as u32;
        self.tree.args.extend(values.iter().map(|&value| Arg { name: None, value }));
        let name = self.tree.symbols.known(what);
        let call = self.add(Expr::Method { name, args: List { start, len: values.len() as u32 } }, class.at);
        self.close(id, StmtKind::Expr(call));
    }
}
