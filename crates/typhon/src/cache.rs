//! Keeps results for later runs, such as compiled programs. The files can be deleted at any time.
//!
//! They are in a folder of the project, so they go away with it. What belongs to no project is in one
//! folder for the user, and so is everything that can't be written into the project.
//!
//! What is kept gets run. But a project can come from anywhere, and others may write into its folder.
//! So every file ends with a seal, which depends on a random key. The key is in a folder of the
//! user, where nobody else can read it.

mod programs;

pub use programs::{Cache, Found};
use std::fs;
use std::hash::{BuildHasher, DefaultHasher, Hasher, RandomState};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The folder in a project.
const FOLDER: &str = ".typhon_cache";
/// The file with the key, in the folder of [`vault`]. Only Typhon gives a file this name, or one that
/// [`file_name`] makes, so it never touches a file of somebody else.
const KEY: &str = "typhon.key";
/// The number of this build of Typhon. Another one can make other code from the same program. The file
/// of Typhon wouldn't do: an update can replace it while a program runs.
const BUILD: &str = env!("TYPHON_BUILD");
/// The files that tell others to leave a folder out, with their texts. The first one is for backups, and
/// starts with the same line everywhere: <https://bford.info/cachedir/>. The second one is for Git.
const MARKS: [(&str, &str); 2] = [
    (
        "CACHEDIR.TAG",
        "Signature: 8a477f597d28d172789f06886806bc55\n\
         # Typhon keeps results here to start faster. `typhon clean` deletes them.\n",
    ),
    (".gitignore", "*\n"),
];
/// The most that a folder keeps. Old results make room for new ones.
const MOST_BYTES: u64 = 100_000_000;

/// What is kept under a name for the code in a folder, from the nearest place to the farthest.
pub fn find(folder: &Path, name: u128) -> impl Iterator<Item = Vec<u8>> {
    let (chosen, global) = (chosen(), global());
    let sealer = vault().as_deref().and_then(key).map(sealer);
    // Looking for the file itself in each folder takes fewer calls than looking for the project.
    let own = folder.ancestors().filter(move |_| chosen.is_none()).map(|folder| folder.join(FOLDER));
    own.chain(global).filter_map(move |folder| {
        let sealer = sealer.clone()?;
        let mut bytes = read(&folder.join(file_name(name)), |result| result.len() <= MOST_BYTES)?;
        let found = bytes.split_off(bytes.len().checked_sub(size_of::<u64>())?);
        (found == seal(sealer, name, &bytes)).then_some(bytes)
    })
}

/// Keeps a result under a name for the code in a folder. If that fails, the next run does the work
/// again.
pub fn keep(folder: &Path, name: u128, mut bytes: Vec<u8>) {
    let (Some(global), Some(vault)) = (global(), vault()) else { return };
    let Some(sealer) = key(&vault).or_else(|| new_key(&vault)).map(sealer) else { return };
    bytes.extend(seal(sealer, name, &bytes));
    let own = if chosen().is_none() { own(folder) } else { None };
    let _ = own.into_iter().chain([global]).any(|folder| write(&folder, &file_name(name), &bytes).is_ok());
}

/// The folder for results in the project around a folder. A project starts at the nearest
/// `pyproject.toml`, or else at the top of its Git repository.
pub fn own(folder: &Path) -> Option<PathBuf> {
    let is_top = |folder: &&Path| ["pyproject.toml", ".git"].iter().any(|name| folder.join(name).exists());
    let own = folder.ancestors().find(is_top)?.join(FOLDER);
    // A link that came with the project could lead anywhere.
    (!own.is_symlink()).then_some(own)
}

/// The folder of the user.
pub fn global() -> Option<PathBuf> {
    chosen().or_else(system::usual)
}

/// The folder with the key. On Windows, only the usual one is certain to be closed to others. Elsewhere, the
/// file itself says whether it is.
fn vault() -> Option<PathBuf> {
    if cfg!(windows) { system::usual() } else { global() }
}

/// The folder inside of the one that somebody wants to have for everything.
fn chosen() -> Option<PathBuf> {
    Some(variable("TYPHON_CACHE_DIR")?.join("typhon"))
}

/// A folder from the environment. A relative one could be in a project that brings its own key.
fn variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute())
}

/// Deletes everything that Typhon wrote into a folder, and returns how many bytes that were. What
/// another process has deleted in the meantime is no problem.
pub fn empty(folder: &Path) -> io::Result<u64> {
    let is_global = global().is_some_and(|global| global == folder);
    let (mut size, mut has_others) = (0, false);
    let entries = || fs::read_dir(folder)?.collect::<io::Result<Vec<_>>>();
    for entry in unless_gone(entries)?.into_iter().flatten() {
        let (path, name) = (entry.path(), entry.file_name().into_string().unwrap_or_default());
        let Some(about) = unless_gone(|| entry.metadata())? else { continue };
        let is_mark = || MARKS.iter().any(|&(mark, text)| name == mark && has_text(&path, text));
        let is_only_global = || is_global && (finished(&name) == KEY || is_from_0_1(&path, &name));
        if about.is_file() && (is_result(&name) || is_only_global()) {
            unless_gone(|| fs::remove_file(&path))?;
            size += about.len();
        } else {
            has_others |= !is_mark();
        }
    }
    if !has_others {
        MARKS.iter().for_each(|(mark, _)| drop(fs::remove_file(folder.join(mark))));
        // This fails if another process keeps something right now.
        let _ = fs::remove_dir(folder);
    }
    Ok(size)
}

/// What `act` returns, or `None` if another process has deleted the file. On Windows, nobody may open
/// a deleted file or folder while somebody still has it open, so this waits for that. A process that
/// gets no turn on a busy computer can take seconds.
fn unless_gone<T>(act: impl Fn() -> io::Result<T>) -> io::Result<Option<T>> {
    let mut tries = if cfg!(windows) { 500 } else { 0 };
    loop {
        match act() {
            Err(problem) if problem.kind() == ErrorKind::NotFound => return Ok(None),
            Err(problem) if problem.kind() == ErrorKind::PermissionDenied && tries > 0 => {
                tries -= 1;
                std::thread::sleep(Duration::from_millis(10));
            }
            done => return done.map(Some),
        }
    }
}

fn has_text(path: &Path, text: &str) -> bool {
    read(path, |about| about.len() == text.len() as u64).is_some_and(|bytes| bytes == text.as_bytes())
}

/// Whether Typhon 0.1 has kept this program. Its names have no ending, so they could be from anyone.
/// But a checksum of the program stands in front of it, after 32 other bytes.
fn is_from_0_1(path: &Path, name: &str) -> bool {
    let is_sound = |bytes: Vec<u8>| {
        let (sum, program) = bytes.get(32..)?.split_first_chunk()?;
        let mut hasher = typhon_base::Hasher::default();
        hasher.add_bytes(program);
        Some(hasher.finish() == u128::from_le_bytes(*sum))
    };
    is_result(&format!("{name}.typhon")) && read(path, |_| true).and_then(is_sound) == Some(true)
}

fn file_name(name: u128) -> String {
    format!("{name:032x}.typhon")
}

/// A name without the number of the process, which follows while the file is written.
fn finished(name: &str) -> &str {
    name.rsplit_once('.').filter(|(_, process)| process.parse::<u32>().is_ok()).map_or(name, |(name, _)| name)
}

/// Whether [`file_name`] made this name.
fn is_result(name: &str) -> bool {
    let number = name.get(..32).and_then(|digits| u128::from_str_radix(digits, 16).ok());
    number.is_some_and(|number| finished(name) == file_name(number))
}

fn key(folder: &Path) -> Option<Vec<u8>> {
    read(&folder.join(KEY), |key| key.len() == 16 && system::is_private(key))
}

fn new_key(folder: &Path) -> Option<Vec<u8>> {
    // With `sudo`, the home folder can be the one of somebody else, who still needs the key.
    if fs::metadata(folder.join(KEY)).is_ok_and(|key| !system::is_own(&key)) {
        return None;
    }
    // The states start with 128 random bits from the system.
    let key = [0, 1].map(|part| RandomState::new().hash_one(part).to_le_bytes()).concat();
    write(folder, KEY, &key).ok().map(|()| key)
}

/// What every seal of this build starts with.
fn sealer(key: Vec<u8>) -> DefaultHasher {
    let mut hasher = DefaultHasher::new();
    hasher.write(&key);
    hasher.write(BUILD.as_bytes());
    hasher
}

/// The name is a part of it, so nobody can pass off one result as another by renaming it.
fn seal(mut sealer: DefaultHasher, name: u128, bytes: &[u8]) -> [u8; 8] {
    sealer.write_u128(name);
    sealer.write(bytes);
    sealer.finish().to_le_bytes()
}

/// Reads a file, but nothing else that can have a name, such as a pipe.
fn read(path: &Path, is_good: impl Fn(&fs::Metadata) -> bool) -> Option<Vec<u8>> {
    let mut file = system::open(path).ok()?;
    let about = file.metadata().ok().filter(|about| about.is_file() && is_good(about))?;
    let mut bytes = vec![0; about.len() as usize];
    file.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Writes a file into a folder of Typhon, which is made if there is none.
fn write(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() as u64 > MOST_BYTES {
        return Err(ErrorKind::FileTooLarge.into());
    }
    system::make_folder(folder)?;
    for (mark, text) in MARKS {
        let mark = folder.join(mark);
        if fs::symlink_metadata(&mark).is_err() {
            put(&mark, text.as_bytes())?;
        }
    }
    let file = folder.join(name);
    if !file.exists() {
        make_room(folder, bytes.len() as u64);
    }
    put(&file, bytes)
}

/// Puts a whole file in its place. Nobody ever sees half of it, even if this process is stopped.
fn put(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let new = file.with_added_extension(std::process::id().to_string());
    let done = system::create(&new).and_then(|mut new| new.write_all(bytes)).and_then(|()| fs::rename(&new, file));
    done.inspect_err(|_| drop(fs::remove_file(&new)))
}

/// Deletes old results until there is room for this many bytes.
fn make_room(folder: &Path, size: u64) {
    let result = |entry: fs::DirEntry| {
        let is_result = entry.file_name().to_str().is_some_and(is_result);
        let about = entry.metadata().ok().filter(|about| about.is_file() && is_result)?;
        // Many systems note only the first use after a change, or none.
        Some((about.accessed().ok()?, about.len(), entry.path()))
    };
    let mut results: Vec<_> = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(result).collect();
    results.sort_unstable();
    let mut size = size + results.iter().map(|(_, size, _)| size).sum::<u64>();
    for (_, old, path) in results {
        if size <= MOST_BYTES {
            break;
        }
        // If this fails, another process was faster.
        let _ = fs::remove_file(path);
        size -= old;
    }
}

/// What every kind of system does in its own way.
#[cfg(unix)]
mod system {
    use super::variable;
    use std::fs::{DirBuilder, File, Metadata, OpenOptions};
    use std::io;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};

    /// The folder of the user, unless they choose another one.
    pub fn usual() -> Option<PathBuf> {
        let folder = variable("XDG_CACHE_HOME").or_else(|| Some(variable("HOME")?.join(".cache")));
        Some(folder?.join("typhon"))
    }

    /// `O_NONBLOCK`. Without it, opening a pipe waits for somebody who writes into it.
    const NEVER_WAIT: i32 = if cfg!(target_os = "macos") { 0x4 } else { 0x800 };

    pub fn open(path: &Path) -> io::Result<File> {
        OpenOptions::new().read(true).custom_flags(NEVER_WAIT).open(path)
    }

    /// Whether a file belongs to this user.
    pub fn is_own(file: &Metadata) -> bool {
        file.uid() == typhon_runtime::geteuid()
    }

    /// Whether a file belongs to this user, and nobody else can read or change it.
    pub fn is_private(file: &Metadata) -> bool {
        is_own(file) && file.mode() & 0o077 == 0
    }

    /// Makes a file for this user alone. Fails if there is something with this name, even a link.
    pub fn create(path: &Path) -> io::Result<File> {
        OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)
    }

    /// Makes a folder for this user alone, unless it exists.
    pub fn make_folder(path: &Path) -> io::Result<()> {
        DirBuilder::new().recursive(true).mode(0o700).create(path)
    }
}

/// The same for Windows. What is in the folder for the data of a user belongs to them, and others can't open it.
/// No file has to say that, because the key is always there.
#[cfg(windows)]
mod system {
    use super::variable;
    use std::fs::{File, Metadata};
    use std::io;
    use std::path::{Path, PathBuf};

    pub use std::fs::create_dir_all as make_folder;

    pub fn usual() -> Option<PathBuf> {
        Some(variable("LOCALAPPDATA")?.join("typhon"))
    }

    pub fn open(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    pub fn is_own(_: &Metadata) -> bool {
        true
    }

    pub fn is_private(_: &Metadata) -> bool {
        true
    }

    pub fn create(path: &Path) -> io::Result<File> {
        File::create_new(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, FileTimes};
    use std::time::UNIX_EPOCH;

    #[test]
    fn a_seal_is_for_one_result() {
        let sealer = |key: u8| sealer(vec![key; 16]);
        let good = seal(sealer(1), 1, b"code");
        assert_eq!(good, seal(sealer(1), 1, b"code"));
        let others = [seal(sealer(2), 1, b"code"), seal(sealer(1), 2, b"code"), seal(sealer(1), 1, b"node")];
        assert!(!others.contains(&good));
    }

    #[test]
    fn only_whole_names_are_results() {
        let name = file_name(0xD41D_8CD9);
        assert!([&name[..], &format!("{name}.17")].into_iter().all(is_result));
        let (digits, large) = (&name[..32], name.to_uppercase());
        let others = [digits, &name[1..], &large, &format!("{digits}.jpg"), &format!("{name}.jpg"), "é.typhon", ""];
        assert!(!others.into_iter().any(is_result));
    }

    #[test]
    fn the_oldest_results_make_room() {
        let folder = std::env::temp_dir().join(format!("typhon-room-{}", std::process::id()));
        write(&folder, KEY, b"").expect("it can be written");
        // Files that are only large on paper. The last one isn't a result.
        for (name, last_use) in [(&file_name(1)[..], 3), (&file_name(2), 1), (&file_name(3), 2), ("notes", 0)] {
            let file = File::create(folder.join(name)).expect("it can be made");
            file.set_len(MOST_BYTES / 3).expect("it can grow");
            let time = UNIX_EPOCH + Duration::from_secs(last_use);
            file.set_times(FileTimes::new().set_accessed(time)).expect("it can be older");
        }
        write(&folder, &file_name(4), b"new").expect("it can be written");
        assert!(write(&folder, &file_name(5), &vec![0; MOST_BYTES as usize + 1]).is_err());
        let is_there = |name: &str| folder.join(name).exists();
        assert_eq!([1, 2, 3, 4].map(|name| is_there(&file_name(name))), [true, false, true, true]);
        assert!([KEY, "notes", MARKS[0].0, MARKS[1].0].into_iter().all(is_there));
        fs::remove_dir_all(folder).expect("it exists");
    }
}
