//! `typhon check --fix`: writes missing types, and applies all fixes that can't break a program
//! that works.
//!
//! A problem that is left after one round can have such a fix too, so this goes on until there are
//! no new ones.

use super::{Group, Left, MOST_ROUNDS, Project, with_typed_examples};
use crate::front;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use typhon_base::{Diagnostic, Source, Span};
use typhon_check::What;

/// The most rounds in which a fix can show that another type is missing.
const MOST_TURNS: usize = 4;

/// Completes a program that has these problems with the types that `typhon check --fix` would
/// write. Returns it with the problems that are left. All messages show the program as it is in the
/// file.
pub fn completed(source: Source, problems: Vec<Diagnostic>) -> Left {
    let lacks_types = problems.iter().any(|problem| problem.code == "E0204");
    // A type can also be too narrow, such as `float` for an `int`.
    let can_help = |problem: &Diagnostic| ["E0201", "E0202", "E0203"].contains(&problem.code);
    if !lacks_types && !problems.iter().any(can_help) {
        return (source, problems);
    }
    let complete = || -> Result<Left, String> {
        let mut project = Project::new(Path::new(source.path()))?;
        (project.is_hidden, project.presumes) = (true, lacks_types);
        let group = project.groups.pop().expect("a file has one");
        let (mut left, _) = project.fix_group(&group, false)?;
        if left.1.is_empty() {
            left.0 = with_typed_examples(project.load(&group)?);
        }
        Ok(left)
    };
    match complete() {
        // If the source has all types, its own problems are shown.
        Ok(left) if left.1.is_empty() || lacks_types => left,
        _ => (source, problems),
    }
}

impl Project {
    /// Finds all problems, and changes nothing.
    pub fn look(&mut self, strict: bool) -> Result<Vec<Left>, String> {
        let look = |group: &Group| {
            let source = with_typed_examples(self.source(group)?);
            let problems = front(&source, strict, false, |_| ()).err().unwrap_or_default();
            Ok((source, problems))
        };
        self.groups.iter().map(look).collect()
    }

    /// Writes all types and applies all safe fixes. Returns what is left to do, and how many
    /// problems are gone.
    pub fn fix(&mut self, strict: bool) -> Result<(Vec<Left>, usize), String> {
        let groups = std::mem::take(&mut self.groups);
        let (mut all, mut fixed) = (vec![], 0);
        for group in &groups {
            let (left, count) = self.fix_group(group, strict)?;
            all.push(left);
            fixed += count;
        }
        self.groups = groups;
        self.mark_guesses();
        Ok((all, fixed))
    }

    fn fix_group(&mut self, group: &Group, strict: bool) -> Result<(Left, usize), String> {
        let mut fixed = 0;
        for turn in 1.. {
            let untyped = self.work_on(group)?;
            let (mut left, count) = self.change_group(group, strict)?;
            fixed += count;
            if count > 0 {
                left = self.without_none(group, strict, left)?;
            }
            // The search for types knows more about those that are missing.
            if count == 0 && !untyped.1.is_empty() {
                return Ok((untyped, fixed));
            }
            if count == 0 || left.1.is_empty() || turn == MOST_TURNS {
                return Ok((left, fixed));
            }
        }
        unreachable!("the last turn returns")
    }

    fn change_group(&mut self, group: &Group, strict: bool) -> Result<(Left, usize), String> {
        let mut fixed = 0;
        for round in 0.. {
            let source = with_typed_examples(self.source(group)?);
            let problems = front(&source, strict, false, |_| ()).err().unwrap_or_default();
            let edits = if round < MOST_ROUNDS { self.safe_edits(&source, &problems) } else { vec![] };
            if edits.is_empty() {
                return Ok(((source, problems), fixed));
            }
            fixed += edits.len();
            self.edit(&source, edits.into_iter().flatten().collect());
        }
        unreachable!("the last round has no edits")
    }

    /// Removes `None` from the results that no longer need it. A function that got a test for
    /// `None` may not return `None`, and then its type is too wide for its callers.
    fn without_none(&mut self, group: &Group, strict: bool, mut left: Left) -> Result<Left, String> {
        let results = self.notes.iter().enumerate().filter(|(_, note)| note.what == What::Result);
        let results: Vec<usize> = results.map(|(at, _)| at).collect();
        for at in results {
            let note = self.notes[at].clone();
            let Some(narrow) = note.ty.strip_suffix(" | None") else { continue };
            let (source, problems) = &left;
            let is_asked = |problem: &Diagnostic| {
                problem.code == "E0206" && source.snippet(problem.main.span).contains(&format!("{}(", note.name))
            };
            let path = PathBuf::from(&note.path);
            let Some(before) = self.texts.get(&path).filter(|_| problems.iter().any(is_asked)).cloned() else {
                continue;
            };
            let start: usize = before.split_inclusive('\n').take(note.line - 1).map(str::len).sum();
            let (above, below) = before.split_at(start);
            let after = below.replacen(&format!(" -> {}", note.ty), &format!(" -> {narrow}"), 1);
            self.texts.insert(path.clone(), format!("{above}{after}"));
            let source = with_typed_examples(self.source(group)?);
            let problems = front(&source, strict, false, |_| ()).err().unwrap_or_default();
            if problems.len() < left.1.len() {
                left = (source, problems);
                self.notes[at].ty = narrow.to_string();
            } else {
                self.texts.insert(path, before);
            }
        }
        Ok(left)
    }

    /// The edits for each problem that has a safe fix, as long as they don't overlap.
    fn safe_edits(&self, source: &Source, problems: &[Diagnostic]) -> Vec<Vec<(Span, String)>> {
        let (mut all, mut taken) = (vec![], BTreeSet::new());
        let others = problems.iter().filter(|problem| match problem.code {
            // Missing types were handled by the search through the whole program.
            "E0204" => false,
            // An `assert` that isn't in the file would be confusing in a traceback.
            "E0206" => !self.is_hidden,
            _ => true,
        });
        for help in others.filter_map(|problem| problem.help.as_ref()).filter(|help| help.is_safe) {
            // If the edit is there already, it didn't help.
            let is_new = |(span, text): &(Span, String)| {
                let file = source.file_of(span.lo);
                let before = &source.text_of(file)[..span.lo as usize - source.range(file).start];
                self.can_write(source, file) && !before.ends_with(text.as_str())
            };
            let is_free = |(span, _): &(Span, String)| taken.iter().all(|&(lo, hi)| span.hi <= lo || hi <= span.lo);
            if help.edits.is_empty() || !help.edits.iter().all(|edit| is_new(edit) && is_free(edit)) {
                continue;
            }
            taken.extend(help.edits.iter().map(|(span, _)| (span.lo, span.hi)));
            all.push(help.edits.clone());
        }
        all
    }
}
