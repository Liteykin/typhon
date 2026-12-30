//! Remembers what the checker has found. Several ways to write the types often lead to the same
//! text, which doesn't have to be checked again.

use std::cell::RefCell;
use std::rc::Rc;
use typhon_base::Source;
use typhon_check::{Answer, Mixing};

#[derive(Default)]
pub struct Answers {
    all: RefCell<Vec<(Source, Mixing, Rc<Answer>)>>,
}

impl Answers {
    /// The types that are missing in a program.
    pub fn types(&self, source: &Source, mixing: Mixing) -> Rc<Answer> {
        let says_it = |of: Mixing, answer: &Answer| of == mixing || of < mixing && mixing < answer.other;
        let known = self
            .all
            .borrow()
            .iter()
            .rev()
            .find_map(|(text, of, answer)| (says_it(*of, answer) && text.is_same(source)).then(|| answer.clone()));
        known.unwrap_or_else(|| {
            let answer = Rc::new(loop {
                let before = source.found();
                let (mut tree, _) = typhon_syntax::parse_partly(source);
                let answer = typhon_check::types(source, &mut tree, mixing);
                if source.found() == before {
                    break answer;
                }
            });
            self.all.borrow_mut().push((source.clone(), mixing, answer.clone()));
            answer
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every remembered answer must be the one that the checker would give.
    #[test]
    fn answers_hold_for_other_ways_to_mix() {
        let mut folders = vec![concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/typing").into()];
        let mut paths: Vec<std::path::PathBuf> = vec![];
        while let Some(folder) = folders.pop() {
            for path in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|extension| extension == "py") {
                    paths.push(path);
                }
            }
        }
        paths.sort();
        let mut count = 0;
        for path in paths.iter().step_by(3) {
            let mut source = Source::new(path.to_string_lossy(), std::fs::read_to_string(path).unwrap());
            if crate::modules::load(&mut source).is_err() {
                continue;
            }
            let all = |mixing: Mixing| {
                let (mut tree, _) = typhon_syntax::parse_partly(&source);
                let answer = typhon_check::types(&source, &mut tree, mixing);
                let found: Vec<_> = answer.found.iter().map(|one| (one.at, one.ty.clone(), one.is_guess)).collect();
                let problems: Vec<_> = answer.problems.iter().map(|one| (one.main.span, one.title.clone())).collect();
                ((found, problems, answer.clashes, answer.has_met_numbers), answer.other)
            };
            let (first, other) = all(Mixing::Nothing);
            for mixing in [Mixing::Classes, Mixing::Everything].into_iter().filter(|&mixing| mixing < other) {
                assert!(all(mixing).0 == first, "{} {mixing:?}", path.display());
                count += 1;
            }
        }
        assert!(count > 20, "{count}");
    }
}
