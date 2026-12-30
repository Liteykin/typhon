//! `typhon check`: finds problems, and fixes those with a safe fix.

use crate::arguments::Change;
use crate::typing::{self, Left, Project};
use crate::{BAD_INPUT, answer_style, answers, front, list, load, say_if_untyped, usage};
use std::path::Path;
use std::process::ExitCode;
use typhon_base::Json;

pub fn check(paths: &[String], change: Change, strict: bool, json: bool) -> ExitCode {
    let mut all_fine = true;
    let mut answers = vec![];
    for path in paths {
        let found = match change {
            Change::Nothing if !Path::new(path).is_dir() => look_at_file(path, strict, json),
            Change::Nothing => look_at_folder(path, strict, json),
            _ => fix(path, change, strict, json),
        };
        match found {
            Ok((is_fine, answer)) => {
                all_fine &= is_fine;
                answers.extend(answer);
            }
            Err(problem) => return usage(&problem),
        }
    }
    match &answers[..] {
        [] => {}
        [one] => say!("{one}\n"),
        _ => say!("{}\n", Json::list(answers)),
    }
    if all_fine { ExitCode::SUCCESS } else { ExitCode::from(BAD_INPUT) }
}

/// Whether nothing is wrong, and the details as data if `--json` asks for them.
type Outcome = Result<(bool, Option<Json>), String>;

fn look_at_file(path: &str, strict: bool, json: bool) -> Outcome {
    let source = typing::with_typed_examples(load(path)?);
    let problems = front(&source, strict, false, |_| ()).err().unwrap_or_default();
    let is_fine = problems.is_empty();
    if json {
        return Ok((is_fine, Some(answers::problems(&[(source, problems)]))));
    }
    if is_fine {
        say!("{path}: no problems{}\n", if strict { ", and everything is proven" } else { "" });
        say!("{}", answers::guesses(&source));
    } else {
        list(&source, &problems);
        say_if_untyped(&problems, path);
    }
    Ok((is_fine, None))
}

fn look_at_folder(path: &str, strict: bool, json: bool) -> Outcome {
    let mut project = Project::new(Path::new(path))?;
    let left = project.look(strict)?;
    let is_fine = project.is_done(&left);
    if json {
        return Ok((is_fine, Some(answers::project(&project, &left, None))));
    }
    if is_fine {
        say!("{path}: no problems in {}\n", answers::files(project.count()));
    }
    show_left(&project, &left);
    say_if_untyped(left.iter().flat_map(|(_, problems)| problems), path);
    Ok((is_fine, None))
}

fn fix(path: &str, change: Change, strict: bool, json: bool) -> Outcome {
    let mut project = Project::new(Path::new(path))?;
    let (left, fixed) = project.fix(strict)?;
    if change == Change::Made {
        project.save()?;
    }
    let is_fine = project.is_done(&left);
    if json {
        return Ok((is_fine, Some(answers::project(&project, &left, Some(fixed)))));
    }
    if change == Change::Shown {
        for (path, before, after) in project.changes() {
            say!("{}", typing::difference(path, &before, after));
        }
    } else {
        say!("{}", answers::fixed(&project.notes, fixed, &left, answer_style()));
    }
    show_left(&project, &left);
    Ok((is_fine, None))
}

/// Lists what is left to do in a project.
fn show_left(project: &Project, left: &[Left]) {
    for (source, problems) in left.iter().filter(|(_, problems)| !problems.is_empty()) {
        list(source, problems);
    }
    for problem in &project.skipped {
        eprintln!("error: {problem}");
    }
}
