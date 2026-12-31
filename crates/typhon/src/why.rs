//! `typhon why`: answers a question about an error code, a line, a function or a whole program.

use crate::{answer_style, answers, codes, usage, with_program};
use std::path::is_separator;
use std::process::ExitCode;
use typhon_base::{Json, Source};
use typhon_lower::Program;

pub fn why(question: &str, json: bool) -> ExitCode {
    // Questions like `main.py:12` and `main.py:area`.
    let (path, part) = match question.rsplit_once(':') {
        Some((path, part)) if !part.contains(is_separator) => (path, Some(part)),
        _ => (question, None),
    };
    if !path.contains(|c| c == '.' || is_separator(c)) {
        return code(question, json);
    }
    with_program(path, false, json, |source, program| match part {
        None => file(source, program, json),
        Some(part) => match part.parse() {
            Ok(number) => line(source, program, number, json),
            Err(_) => function(source, program, part, json),
        },
    })
}

fn code(name: &str, json: bool) -> ExitCode {
    match codes::find(name) {
        Some(code) if json => say!("{}\n", answers::code_json(code)),
        Some(code) => say!("{}", answers::code(code, answer_style())),
        None => {
            return usage(&format!(
                "there is no error code `{name}`; `typhon why` lists them, and `typhon why main.py` asks about a program"
            ));
        }
    }
    ExitCode::SUCCESS
}

fn file(source: &Source, program: &Program, json: bool) -> ExitCode {
    let insight = typhon_insight::insight(source, program);
    if json {
        let lines = Json::list(insight.lines.iter().map(|(&spot, line)| answers::line_json(source, spot, line)));
        let own = insight.functions.iter().filter(|f| !Source::is_library(f.spot.0));
        let functions = Json::list(own.map(|f| answers::definition_json(source, &insight, f)));
        let (path, bytes) = (source.path().into(), insight.size.into());
        say!("{}\n", Json::Object(vec![("file", path), ("bytes", bytes), ("lines", lines), ("functions", functions)]));
    } else {
        say!("{}", answers::file(source, &insight, answer_style()));
    }
    ExitCode::SUCCESS
}

fn line(source: &Source, program: &Program, number: usize, json: bool) -> ExitCode {
    let lines = source.written_text(Source::MAIN).lines().count();
    if !(1..=lines).contains(&number) {
        return usage(&format!("`{}` has lines 1 to {lines}", source.path()));
    }
    let insight = typhon_insight::insight(source, program);
    let spot = (Source::MAIN, number);
    match insight.lines.get(&spot) {
        line if !json => say!("{}", answers::line(source, spot, line, answer_style())),
        line => {
            let lines = Json::list(line.map(|line| answers::line_json(source, spot, line)));
            say!("{}\n", Json::Object(vec![("file", source.path().into()), ("lines", lines)]));
        }
    }
    ExitCode::SUCCESS
}

fn function(source: &Source, program: &Program, name: &str, json: bool) -> ExitCode {
    let insight = typhon_insight::insight(source, program);
    let own: Vec<_> = insight.functions.iter().filter(|f| !Source::is_library(f.spot.0)).collect();
    let shown: Vec<_> = own.iter().filter(|f| f.name == name).collect();
    if shown.is_empty() {
        let names: Vec<_> = own.iter().map(|f| format!("`{}`", f.name)).collect();
        return usage(&format!("`{}` has no function `{name}`, only {}", source.path(), names.join(", ")));
    }
    if json {
        let list = Json::list(shown.iter().map(|f| answers::definition_json(source, &insight, f)));
        say!("{}\n", Json::Object(vec![("file", source.path().into()), ("functions", list)]));
    } else {
        let texts: Vec<_> = shown.iter().map(|f| answers::definition(source, &insight, f, answer_style())).collect();
        say!("{}", texts.join("\n"));
    }
    ExitCode::SUCCESS
}
