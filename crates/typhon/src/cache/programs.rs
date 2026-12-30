//! Compiled programs of earlier runs, one for each source file.

use std::path::PathBuf;
use typhon_base::{Hasher, Source};
use typhon_native::Program;

/// Compiling fewer bytes than this is quicker than looking for an earlier result.
const SMALLEST: usize = 1000;

pub struct Cache {
    folder: PathBuf,
    name: u128,
    /// The fingerprint of the source.
    fingerprint: [u8; 16],
}

/// What the cache has for a source file.
pub enum Found {
    /// Exactly this program.
    Same(Program),
    /// An earlier version of the program, if there is one.
    Other(Option<Program>),
}

impl Cache {
    /// Finds the place for a program, unless the program is small.
    pub fn new(source: &Source) -> Option<Cache> {
        let files = || (0..source.files().len()).filter(|&file| !Source::is_library(file));
        if files().map(|file| source.text_of(file).len()).sum::<usize>() < SMALLEST {
            return None;
        }
        let path = std::fs::canonicalize(source.path()).ok()?;
        let mut name = Hasher::default();
        name.add_bytes(path.as_os_str().as_encoded_bytes());
        let mut hasher = Hasher::default();
        for file in files() {
            // A program can read this path with `__file__`.
            hasher.add_bytes(source.full_path(file).as_bytes());
            hasher.add_bytes(source.files()[file].path.as_bytes());
            hasher.add_bytes(source.text_of(file).as_bytes());
        }
        let folder = path.parent()?.to_path_buf();
        Some(Cache { folder, name: name.finish(), fingerprint: hasher.finish().to_le_bytes() })
    }

    pub fn find(&self) -> Found {
        let mut old = None;
        for bytes in super::find(&self.folder, self.name) {
            let (fingerprint, program) = bytes.split_first_chunk().expect("it is as `keep` wrote it");
            if *fingerprint == self.fingerprint
                && let Some(program) = Program::load(program)
            {
                return Found::Same(program);
            }
            old = old.or_else(|| Program::load(program));
        }
        Found::Other(old)
    }

    /// Keeps a program for the next run.
    pub fn keep(&self, program: &Program) {
        super::keep(&self.folder, self.name, [&self.fingerprint, &program.save()[..]].concat());
    }
}
