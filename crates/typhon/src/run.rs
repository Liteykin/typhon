//! `typhon run`: compiles a program, runs it, and explains what went wrong.

use crate::cache::{Cache, Found};
use crate::typing::{self, with_typed_examples};
use crate::{again, compile, report, style};
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{LazyLock, Mutex, OnceLock};
use typhon_base::Source;
use typhon_check::Locals;
use typhon_native::{Halt, Options, Step};
use typhon_runtime::{Told, complain, exit_code, show};
use typhon_syntax::entry;

/// Runs a program with these arguments, and ends with its exit status. The first argument is its own
/// name.
pub fn run(source: &Source, arguments: Vec<String>) -> ExitCode {
    let cache = Cache::new(source);
    // The program with all of its missing types. This is rarely needed if the program was compiled
    // before.
    let typed = OnceLock::new();
    let native = match cache.as_ref().map(Cache::find) {
        Some(Found::Same(native)) => native,
        found => {
            let old = if let Some(Found::Other(old)) = found { old } else { None };
            let compiled = compile(with_typed_examples(source.clone()), false, |source, program| {
                let _ = typed.set(source.clone());
                typhon_native::compile(program, old.as_ref(), Options::default())
            });
            let native = match compiled {
                Ok(native) => native,
                Err((source, problems)) => return report(&source, &problems),
            };
            if let Some(cache) = &cache {
                cache.keep(&native);
            }
            native
        }
    };
    let typed = &LazyLock::new(|| typed.into_inner().unwrap_or_else(|| typed_again(source)));
    let path =
        |path: &str| std::path::absolute(path).map_or(path.to_string(), |path| path.to_string_lossy().into_owned());
    let wider = |native: &typhon_native::Program| {
        let program = again(typed, |tree, checked| {
            let program = typhon_lower::Program::new(tree, checked);
            typhon_native::compile(&program, Some(native), Options { wide: true, ..Options::default() })
        });
        program.unwrap_or_else(|_| unreachable!("it compiled before"))
    };
    // Shows the exceptions that the program has caught. Most of the work is reading its source
    // again, so a single thread does that once and waits for more of them.
    let shows = |caught: Receiver<Vec<Told>>, shown: Sender<String>| {
        let done = again(typed, |tree, checked| {
            let program = typhon_lower::Program::new(tree, checked);
            let mut locals = Locals::new(&tree.symbols);
            let entry = |step: Step| entry(typed, &path, &tree.imported, program.name(step.function), step.span);
            for told in caught {
                let raised = native.raised(&told, |function| program.function(function, &mut locals));
                let _ = shown.send(show(&raised, entry, false));
            }
        });
        done.unwrap_or_else(|_| unreachable!("it compiled before"));
    };
    // The places in the source are only needed after an error.
    let explain = |stop: &Halt| {
        if let Some((message, status)) = stop.exit() {
            complain(message);
            return status;
        }
        let explained = again(typed, |tree, checked| {
            let program = typhon_lower::Program::new(tree, checked);
            let mut locals = Locals::new(&tree.symbols);
            let reason = native.explain(stop, |function| program.function(function, &mut locals));
            let entry = |step: Step| entry(typed, &path, &tree.imported, program.name(step.function), step.span);
            let text = show(&reason.raised, entry, style().color);
            complain(&text);
            exit_code(reason.failure)
        });
        explained.unwrap_or_else(|_| unreachable!("it compiled before"))
    };
    let status = std::thread::scope(|scope| {
        let thread = LazyLock::new(|| {
            let ((caught, from), (to, shown)) = (channel(), channel());
            scope.spawn(move || shows(from, to));
            Mutex::new((caught, shown))
        });
        let show = |told| {
            let ends = thread.lock().expect("nothing fails in here");
            ends.0.send(told).expect("it waits for this");
            ends.1.recv().expect("it answers each time")
        };
        native.run(arguments, wider, show, explain)
    });
    // The next run then has the wide versions from the start.
    if let (Some(cache), Some(wider)) = (&cache, native.wider()) {
        cache.keep(wider);
    }
    // An `ExitCode` only has room for a byte, and Windows has more.
    std::process::exit(status)
}

/// Finds the missing types of a program that was compiled before.
#[cold]
fn typed_again(source: &Source) -> Source {
    let typed = with_typed_examples(source.clone());
    match again(&typed, |_, _| ()) {
        Err(problems) => typing::completed(typed, problems).0,
        Ok(()) => typed,
    }
}
