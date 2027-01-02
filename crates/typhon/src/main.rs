//! The `typhon` command.

#![forbid(unsafe_code)]

/// Prints an answer. A reader may stop early, as in `typhon why | head`, so errors are ignored.
macro_rules! say {
    ($($text:tt)*) => { drop(std::io::Write::write_fmt(&mut std::io::stdout(), format_args!($($text)*))) };
}

mod answers;
mod arguments;
mod build;
mod cache;
mod check;
mod clean;
mod codes;
mod folders;
mod modules;
mod run;
mod typing;
mod update;
mod why;

use arguments::{Command, Emit, HELP};
use std::io::{IsTerminal, Write};
use std::process::ExitCode;
use typhon_base::render::{Style, render};
use typhon_base::{Diagnostic, Source};
use typhon_check::{Checked, Locals};
use typhon_lower::Program;
use typhon_syntax::Tree;
use typing::Left;

/// The exit status if the code has errors, or the command was wrong.
const BAD_INPUT: u8 = 2;

fn main() -> ExitCode {
    let command = match arguments::read(std::env::args().skip(1).collect()) {
        Ok(command) => command,
        Err(problem) => return usage(&problem),
    };
    match command {
        Command::Help => say!("{HELP}"),
        Command::Version => say!("typhon {}\n", env!("CARGO_PKG_VERSION")),
        Command::Run(path, mut args) => {
            let source = load(&path);
            args.insert(0, path);
            let status = match source {
                Ok(source) => run::run(&source, args),
                Err(problem) => return usage(&problem),
            };
            // Windows also has statuses that don't fit in the single byte of an ExitCode.
            return match status {
                Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or_else(|_| std::process::exit(code))),
                Err(code) => code,
            };
        }
        Command::Build { path, output, emit, strict } => {
            return with_program(&path, strict, false, |source, program| match emit {
                Emit::Program => build::build(source, program, output.as_deref()),
                Emit::Assembly => build::assembly(source, program),
                Emit::Ir => show_ir(program),
            });
        }
        Command::Check { paths, change, strict, json } => return check::check(&paths, change, strict, json),
        Command::Why { question: None, .. } => say!("{}", answers::guide(HELP)),
        Command::Why { question: Some(question), json } => return why::why(&question, json),
        Command::Clean { path, all } => return clean::clean(path.as_deref().unwrap_or("."), all),
        Command::Update(version) => return update::update(version),
    }
    ExitCode::SUCCESS
}

fn style() -> Style {
    Style { color: std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none() }
}

/// The style for answers, which go to the standard output.
fn answer_style() -> Style {
    Style { color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() }
}

fn usage(problem: &str) -> ExitCode {
    let _ = writeln!(std::io::stderr(), "{}: {problem}", style().paint("1;31", "error"));
    ExitCode::from(BAD_INPUT)
}

/// Reads a program and the files that it imports.
fn load(path: &str) -> Result<Source, String> {
    let text = std::fs::read_to_string(path).map_err(|problem| modules::unreadable(path.as_ref(), &problem))?;
    let mut source = Source::new(path, text);
    modules::load(&mut source)?;
    Ok(source)
}

/// Passes a program to `then`, or shows what is wrong with it.
fn with_program(path: &str, strict: bool, json: bool, then: impl Fn(&Source, &Program) -> ExitCode) -> ExitCode {
    let source = match load(path) {
        Ok(source) => typing::with_typed_examples(source),
        Err(problem) => return usage(&problem),
    };
    match compile(source, strict, then) {
        Ok(status) => status,
        Err(left) if json => {
            say!("{}\n", answers::problems(&[left]));
            ExitCode::from(BAD_INPUT)
        }
        Err((source, problems)) => report(&source, &problems),
    }
}

/// Passes a program to `then` if there are no problems. Without strict mode, types that the
/// compiler finds may be missing.
fn compile<T>(source: Source, strict: bool, then: impl Fn(&Source, &Program) -> T) -> Result<T, Left> {
    let problems = match front(&source, strict, true, |program| then(&source, program)) {
        Ok(done) => return Ok(done),
        Err(problems) => problems,
    };
    let (source, problems) = if strict { (source, problems) } else { typing::completed(source, problems) };
    if !problems.is_empty() {
        return Err((source, problems));
    }
    front(&source, strict, true, |program| then(&source, program)).map_err(|problems| (source, problems))
}

/// Parses and checks a file, and passes the program to `then` if there are no problems. If `then`
/// compiles the program, `compiles` keeps the results of the search for problems for it.
fn front<T>(
    source: &Source,
    strict: bool,
    compiles: bool,
    then: impl FnOnce(&Program) -> T,
) -> Result<T, Vec<Diagnostic>> {
    again(source, |tree, checked| {
        let program = Program::new(tree, checked);
        let mut problems = typhon_insight::certain(source, &program, compiles && !strict);
        if problems.is_empty() && strict {
            problems = typhon_insight::strict(source, &program);
        }
        if problems.is_empty() { Ok(then(&program)) } else { Err(problems) }
    })?
}

/// Like [`front`], for a program that is known to have no problems, or if only its types matter.
fn again<T>(source: &Source, then: impl FnOnce(&Tree, &Checked) -> T) -> Result<T, Vec<Diagnostic>> {
    loop {
        match checked(source) {
            Ok((tree, checked)) => return Ok(then(&tree, &checked)),
            Err(problems) if !rules_out(source, &problems) => return Err(with_folders(source, problems)),
            // Without these examples, there may be no problem left.
            Err(_) => {}
        }
    }
}

/// Parses and checks a program, and does it again if only the checker sees which part of the library
/// it needs, or what has to be an object.
fn checked(source: &Source) -> Result<(Tree<'_>, Checked), Vec<Diagnostic>> {
    loop {
        let before = source.found();
        let mut tree = typhon_syntax::parse(source)?;
        match typhon_check::check(source, &mut tree) {
            Err(_) if source.found() != before => {}
            result => return result.map(|checked| (tree, checked)),
        }
    }
}

/// Rules out examples that are meant to show an exception, but can't be compiled because of their
/// types. Python only notices such a mistake when it runs the example.
#[cold]
fn rules_out(source: &Source, problems: &[Diagnostic]) -> bool {
    let is_about_types = |problem: &&Diagnostic| ["E0201", "E0203", "E0205", "E0206"].contains(&problem.code);
    let examples = problems.iter().filter(is_about_types).filter_map(|p| source.example_at(p.main.span.lo));
    examples.fold(false, |found, (example, _)| source.rule_out(example) || found)
}

/// Adds a hint to imports that fail because the module is in a folder above the program. Python
/// only finds it if `PYTHONPATH` has that folder.
#[cold]
fn with_folders(source: &Source, problems: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let hint = |problem: Diagnostic| {
        if problem.code != "E0305" {
            return problem;
        }
        match modules::above(source.path(), source.snippet(problem.main.span)) {
            Some(folder) => {
                let folder = folder.display();
                problem.help(format!("it is in `{folder}`, where Python and Typhon look if `PYTHONPATH` has that"))
            }
            None => problem,
        }
    };
    problems.into_iter().map(hint).collect()
}

fn report(source: &Source, problems: &[Diagnostic]) -> ExitCode {
    list(source, problems);
    say_if_untyped(problems, source.path());
    ExitCode::from(BAD_INPUT)
}

/// Suggests `typhon check --fix` for code without types, instead of fixing one error after the
/// other.
fn say_if_untyped<'p>(problems: impl IntoIterator<Item = &'p Diagnostic>, path: &str) {
    const MANY: usize = 3;
    let is_untyped = |problem: &&Diagnostic| {
        let ends = ["needs a type", "needs a return type", "need types"];
        problem.code == "E0204" && ends.iter().any(|end| problem.title.ends_with(end))
    };
    if problems.into_iter().filter(is_untyped).count() >= MANY {
        eprintln!("`typhon check --fix {path}` writes the missing types");
    }
}

fn list(source: &Source, problems: &[Diagnostic]) {
    let mut out = String::new();
    for problem in problems {
        out += &render(source, problem, style());
        out.push('\n');
    }
    let count = if problems.len() == 1 { "1 error".into() } else { format!("{} errors", problems.len()) };
    let path_of = |problem: &Diagnostic| source.path_of(source.written(problem.main.span));
    let first = problems.first().map_or(source.path(), path_of);
    let others = problems.iter().any(|problem| path_of(problem) != first);
    out += &format!("{count} in {first}{}\n", if others { " and other files" } else { "" });
    let _ = std::io::stderr().write_all(out.as_bytes());
}

fn show_ir(program: &Program) -> ExitCode {
    let mut locals = Locals::new(&program.tree.symbols);
    let mut out = String::new();
    for function in 0..=program.module() {
        let mut ir = program.function(function, &mut locals);
        typhon_ir::ranges(&mut ir, |_| {});
        out += &format!("{ir}\n");
    }
    say!("{out}");
    ExitCode::SUCCESS
}
