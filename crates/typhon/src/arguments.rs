//! Reads the command line.

pub const HELP: &str = "\
Typhon turns typed Python into native code.

Usage:
  typhon run <file.py> [args]  Compile in an instant and run, for everyday work
  typhon build <file.py>       Make the fastest program LLVM can, as one file to ship
  typhon check <path>...       Find problems in files and folders, and fix them
  typhon why [question]        What a line costs, how a function can fail, what an error means
  typhon clean [path]          Delete what `run` has kept in this project to start faster
  typhon update [version]      Replace this program with the newest version, or with another one

`run` and `build` work out the types that nobody wrote, and start only if they find all of them.
The file stays as it is. `check --fix` writes them into it.

Options for `check`:
  --fix        Write missing types and all changes that can't break anything
  --diff       A dry run: show what `--fix` would change, and leave the files alone
  --strict     Accept nothing that could go wrong unseen. Every number has to fit, every index
               and key has to exist, and every exception has to be caught

Options for `build`:
  -o <file>    Where to put the program
  --strict     The same as for `check`
  --emit ir    Print the compiler's internal form instead, or the machine code with `asm`

Options for `clean`:
  --all        Also delete what is kept outside of projects. All projects then compile anew

Questions for `why`:
  app.py       What is slow or checked inside of loops
  app.py:12    What this line costs, and what is proven about it
  app.py:area  How this function can fail, and what depends on it
  E0201        What this error means, with an example
               Without a question: all rules on one page, for people and AI models

`check` and `why` take `--json` for the full reasoning as data.

Programs exit with 1 after a Python exception, and with 3 when Typhon has to stop
where Python would carry on. Errors in the code exit with 2.
";

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    /// The file, and the arguments of the program.
    Run(String, Vec<String>),
    Build {
        path: String,
        output: Option<String>,
        emit: Emit,
        strict: bool,
    },
    Check {
        paths: Vec<String>,
        change: Change,
        strict: bool,
        json: bool,
    },
    Why {
        question: Option<String>,
        json: bool,
    },
    Clean {
        path: Option<String>,
        all: bool,
    },
    /// The version, or the newest one.
    Update(Option<String>),
}

/// What `typhon build` writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Emit {
    Program,
    Ir,
    Assembly,
}

/// What `typhon check` does about the problems that it can fix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Nothing,
    Shown,
    Made,
}

/// Reads the command line without the name of `typhon` itself. An error says what is wrong with it.
pub fn read(args: Vec<String>) -> Result<Command, String> {
    let mut args = args.into_iter();
    let Some(command) = args.next() else { return Ok(Command::Help) };
    // Everything after the file is for the program, even `--help`.
    if command == "run" {
        return match args.next() {
            Some(path) if !path.starts_with('-') => Ok(Command::Run(path, args.collect())),
            Some(option) if is_help(&option) => Ok(Command::Help),
            Some(option) => {
                Err(format!("`typhon run` has no `{option}`; what comes after the file is for the program"))
            }
            None => Err("`typhon run` needs a file, for example `typhon run main.py`".into()),
        };
    }
    let options: &[&str] = match &command[..] {
        "version" | "--version" | "-V" => return Ok(Command::Version),
        "build" => &["-o", "--strict", "--emit"],
        "check" => &["--fix", "--diff", "--strict", "--json"],
        "why" => &["--json"],
        "clean" => &["--all"],
        "update" => &[],
        help if is_help(help) => return Ok(Command::Help),
        file if file.ends_with(".py") => {
            return Err(format!("`{file}` is no command; `typhon run {file}` runs it"));
        }
        other => return Err(format!("there is no command `{other}`; `typhon help` lists them")),
    };
    let (mut others, mut given) = (vec![], vec![]);
    let (mut output, mut emit) = (None, Emit::Program);
    while let Some(arg) = args.next() {
        match &arg[..] {
            help if is_help(help) => return Ok(Command::Help),
            option if option.starts_with('-') && !options.contains(&option) => {
                return Err(format!("`typhon {command}` has no `{option}`; `typhon help` lists what there is"));
            }
            "-o" => output = Some(args.next().ok_or("`-o` needs the name of a file")?),
            "--emit" => {
                emit = match args.next().as_deref() {
                    Some("ir") => Emit::Ir,
                    Some("asm") => Emit::Assembly,
                    _ => return Err("`--emit` needs `ir` or `asm`".into()),
                }
            }
            option if option.starts_with('-') => given.push(arg),
            _ => others.push(arg),
        }
    }
    let has = |option: &str| given.iter().any(|given| given == option);
    let (strict, json) = (has("--strict"), has("--json"));
    match (&command[..], others.len()) {
        ("build", 1) => Ok(Command::Build { path: others.remove(0), output, emit, strict }),
        ("build", 0) => Err("`typhon build` needs a file, for example `typhon build main.py`".into()),
        ("check", 0) => Err("`typhon check` needs a file or a folder, for example `typhon check app/`".into()),
        ("check", _) => {
            let change = match (has("--diff"), has("--fix")) {
                (true, _) => Change::Shown,
                (false, true) => Change::Made,
                (false, false) => Change::Nothing,
            };
            Ok(Command::Check { paths: others, change, strict, json })
        }
        ("why", 0 | 1) => Ok(Command::Why { question: others.pop(), json }),
        ("clean", 0 | 1) => Ok(Command::Clean { path: others.pop(), all: has("--all") }),
        ("update", 0 | 1) => Ok(Command::Update(others.pop())),
        _ => Err(format!("`typhon {command}` takes one at a time, and this is `{}`", others.join("` and `"))),
    }
}

fn is_help(arg: &str) -> bool {
    matches!(arg, "help" | "--help" | "-h")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(line: &str) -> Result<Command, String> {
        read(line.split_whitespace().map(String::from).collect())
    }

    #[test]
    fn options_can_stand_anywhere() {
        let wanted = Command::Check { paths: vec!["app".into()], change: Change::Shown, strict: true, json: false };
        assert_eq!(found("check --diff --strict app").as_ref(), Ok(&wanted));
        assert_eq!(found("check app --strict --fix --diff").as_ref(), Ok(&wanted));
        let build = |output: &str, emit| Command::Build {
            path: "a.py".into(),
            output: (!output.is_empty()).then(|| output.into()),
            emit,
            strict: false,
        };
        assert_eq!(found("build -o a a.py"), Ok(build("a", Emit::Program)));
        assert_eq!(found("build a.py --emit asm"), Ok(build("", Emit::Assembly)));
        assert_eq!(found("why"), Ok(Command::Why { question: None, json: false }));
        assert_eq!(found("clean"), Ok(Command::Clean { path: None, all: false }));
        assert_eq!(found("clean --all app"), Ok(Command::Clean { path: Some("app".into()), all: true }));
        assert_eq!(found("update"), Ok(Command::Update(None)));
        assert_eq!(found("update 0.1.1"), Ok(Command::Update(Some("0.1.1".into()))));
    }

    #[test]
    fn a_program_gets_all_that_follows() {
        let args = ["--help", "-o", "--json"].map(String::from).to_vec();
        assert_eq!(found("run a.py --help -o --json"), Ok(Command::Run("a.py".into(), args)));
    }

    #[test]
    fn mistakes_get_an_answer() {
        for line in
            ["run", "run --fast a.py", "build", "build a.py b.py", "build a.py -o", "build a.py --emit", "check"]
        {
            assert!(found(line).is_err(), "{line}");
        }
        for line in ["check --fast a.py", "why --strict a.py", "why a.py b.py", "clean a b", "a.py", "test"] {
            assert!(found(line).is_err(), "{line}");
        }
        for line in ["update --version 0.1.1", "update 0.1.0 0.1.1"] {
            assert!(found(line).is_err(), "{line}");
        }
    }
}
