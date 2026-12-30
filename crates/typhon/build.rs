//! Gives each build of Typhon a number, so that no build runs what another one has compiled. It comes
//! from the source of all crates, because each of them can change what becomes of a program.

use std::env::var;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

fn main() {
    let mut hasher = DefaultHasher::new();
    ["TARGET", "PROFILE", "CARGO_ENCODED_RUSTFLAGS"].map(|name| var(name).ok()).hash(&mut hasher);
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("it is next to the others");
    let project = crates.parent().expect("it is in the project");
    let mut paths = ["Cargo.toml", "Cargo.lock"].map(|name| project.join(name)).to_vec();
    paths.extend(inside(crates).iter().flat_map(|one| ["Cargo.toml", "build.rs", "src"].map(|name| one.join(name))));
    for path in paths.iter().filter(|path| path.exists()) {
        println!("cargo::rerun-if-changed={}", path.display());
        add(path, &mut hasher);
    }
    println!("cargo::rustc-env=TYPHON_BUILD={:016x}", hasher.finish());
}

fn add(path: &Path, hasher: &mut DefaultHasher) {
    path.file_name().hash(hasher);
    if path.is_dir() {
        inside(path).iter().for_each(|path| add(path, hasher));
    } else {
        fs::read(path).expect("the source can be read").hash(hasher);
    }
}

/// The source in a folder, in the same order everywhere. Editors and systems leave files there whose names
/// start with a dot.
fn inside(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).expect("the source can be read");
    let entries = entries.map(|entry| entry.expect("the source can be read"));
    let source = entries.filter(|entry| !entry.file_name().as_encoded_bytes().starts_with(b"."));
    let mut paths: Vec<_> = source.map(|entry| entry.path()).collect();
    paths.sort();
    paths
}
