//! Joins the files of Python's library for the system that Typhon is built for, and finds out what each
//! part of them needs. That is the same for all programs, so none of it is left to do when one is compiled.

#[allow(dead_code, reason = "this writes down what only the compiler reads")]
#[path = "src/parts.rs"]
mod parts;

use parts::{BYTES, ENUMS, IS_NAME, Named, OF_ERRORS, PADDING, Part, Row, method};
use std::collections::HashMap;
use std::env::var;
use std::fmt::{Display, Formatter, Result};
use std::fs;
use std::path::Path;

/// What Python brings along and is easiest to say in Python, in the order of its files. A program only
/// gets what it uses, and nobody can import what is in `builtins`.
const MODULES: &str = "\
    builtins io builtins.functions builtins.bytes builtins.any builtins.values builtins.based builtins.enums \
    builtins.checks builtins.formats builtins.expat builtins.mail builtins.mail_headers builtins.mail_parser \
    builtins.sax_sources builtins.dom builtins.dom_names builtins.elements email email.base64mime email.charset \
    email.encoders email.errors email.feedparser email.generator email.header email.iterators email.message \
    email.mime email.mime.application email.mime.audio email.mime.base email.mime.image email.mime.message \
    email.mime.multipart email.mime.nonmultipart email.mime.text email.parser email.policy email.quoprimime \
    email.utils antigravity builtins.environ sys collections collections.abc copy copyreg contextlib array \
    builtins.archives cmd codecs compression compression.zstd contextvars csv atexit builtins.streams \
    builtins.wrapped builtins.system builtins.signals builtins.accounts builtins.programs builtins.languages \
    builtins.moments builtins.contexts builtins.abstract builtins.protocols builtins.typing configparser \
    dataclasses bz2 calendar colorsys curses curses.ascii decimal encodings encodings.aliases faulthandler fcntl \
    filecmp fileinput fractions functools argparse asyncio base64 binascii bisect datetime dbm dbm.dumb difflib \
    doctest fnmatch gc genericpath getopt getpass gettext glob graphlib grp gzip hashlib heapq hmac html \
    html.entities html.parser http ipaddress itertools errno json json.tool cmath keyword linecache locale logging \
    logging.handlers lzma marshal math mimetypes mmap msvcrt netrc ntpath numbers optparse os pathlib pathlib.types \
    pickle pickletools platform pdb plistlib posix posixpath pprint pwd pyexpat pyexpat.errors pyexpat.model queue \
    quopri random re builtins.raw reprlib resource sched secrets select selectors shlex shutil shelve signal socket \
    stat string string.templatelib statistics struct subprocess syslog tarfile tempfile termios textwrap this time \
    timeit token tomllib traceback tty types unicodedata unittest urllib urllib.parse uuid warnings wave weakref \
    webbrowser xml xml.dom xml.dom.NodeFilter xml.dom.domreg xml.dom.expatbuilder xml.dom.minicompat \
    xml.dom.minidom xml.dom.pulldom xml.dom.xmlbuilder xml.etree xml.etree.ElementInclude xml.etree.ElementPath \
    xml.etree.ElementTree xml.parsers xml.sax xml.sax._exceptions xml.sax.expatreader xml.sax.handler \
    xml.sax.saxutils xml.sax.xmlreader xml.utils zipfile zipfile._path zlib zoneinfo";

/// Modules that are the same as another one, apart from `os.path`.
const SAME: [(&str, &str); 7] = [
    ("compression.bz2", "bz2"),
    ("compression.gzip", "gzip"),
    ("compression.lzma", "lzma"),
    ("compression.zlib", "zlib"),
    ("xml.parsers.expat", "pyexpat"),
    ("xml.parsers.expat.errors", "pyexpat.errors"),
    ("xml.parsers.expat.model", "pyexpat.model"),
];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/parts.rs");
    println!("cargo::rerun-if-changed=src/library");
    let (mut all, mut files) = (String::new(), vec![]);
    for module in MODULES.split(' ') {
        let lo = all.len();
        all += &text_of(module);
        files.push((module, lo, all.len()));
        all.extend(std::iter::repeat_n('\0', PADDING));
    }
    let own_paths = if target("OS") == "windows" { "ntpath" } else { "posixpath" };
    let same: Vec<(&str, &str)> = SAME.into_iter().chain([("os.path", own_paths)]).collect();
    let tables = [
        format!("pub const OWN_PATHS: &str = {own_paths:?};\n"),
        format!("pub const SAME: [(&str, &str); {}] = {same:?};\n", same.len()),
        format!("pub const FILES: [(&str, usize, usize); {}] = {files:?};\n", files.len()),
        Tables::new(&all, &files, &same).to_string(),
    ];
    let folder = var("OUT_DIR").expect("Cargo sets it");
    let write = |name: &str, text: &str| fs::write(Path::new(&folder).join(name), text).expect("there is room");
    write("library.py", &all);
    write("tables.rs", &tables.concat());
}

/// What Typhon is built for, which doesn't have to be the computer that builds it.
fn target(what: &str) -> String {
    var(format!("CARGO_CFG_TARGET_{what}")).expect("Cargo sets it")
}

/// The text of a module. Some consist of several files, because systems and processors differ.
fn text_of(module: &str) -> String {
    let (system, processor) = (target("OS"), target("ARCH"));
    let family = if system == "windows" { "windows" } else { "unix" };
    let read = |path: &str| match Path::new("src/library").join(path).with_extension("py") {
        path if path.exists() => fs::read_to_string(path).expect("it is text"),
        _ => String::new(),
    };
    let path = module.strip_prefix("builtins.").unwrap_or(module).replace('.', "/");
    let mut text = read(&path);
    if module == "pathlib" {
        let own = if family == "windows" { "PureWindowsPath" } else { "PurePosixPath" };
        text += &format!("\nclass _OwnPath({own}): pass\n{}", read("pathlib/files"));
    }
    if system != family {
        text += &read(&format!("{path}/{system}"));
    }
    text += &read(&format!("{path}/{family}"));
    text += &read(&format!("{path}/{system}/{processor}"));
    assert!(!text.is_empty(), "there is no file for `{module}`");
    text
}

/// The parts of the library and what they need, all as numbers.
#[derive(Default)]
struct Tables<'a> {
    /// Where the text of the library has each name that a part can be meant by, and its length.
    names: Vec<(u32, u8)>,
    /// The number of each name.
    ids: HashMap<&'a str, usize>,
    /// The parts that each name can mean.
    leads: Vec<Vec<usize>>,
    parts: Vec<Row>,
    names_of_parts: Vec<u16>,
    needs: Vec<u16>,
    /// For each file, its first part, the first one that is a method, and where those of the next file start.
    of_files: Vec<(u16, u16, u16)>,
    /// The files that change the arguments of an exception.
    set_arguments: Vec<usize>,
    /// The file that gets functions for the formats in a program.
    with_formats: u8,
}

impl<'a> Tables<'a> {
    fn new(all: &'a str, files: &[(&str, usize, usize)], same: &[(&str, &str)]) -> Tables<'a> {
        let mut tables = Tables::default();
        let file_named = |module: &str| {
            let module = same.iter().find(|same| same.0 == module).map_or(module, |same| same.1);
            files.iter().position(|file| file.0 == module)
        };
        let split = |&(module, lo, hi): &(&str, usize, usize)| parts::parts(&all[lo..hi], module);
        let split: Vec<Vec<Part>> = files.iter().map(split).collect();
        for (file, parts) in split.iter().enumerate() {
            tables.add(file, files[file], all, parts, file_named);
        }
        tables.with_formats = file_named("struct").expect("it is a part of the library") as u8 + 1;
        for (file, parts) in split.iter().enumerate() {
            let text = &all[files[file].1..files[file].2];
            for (index, part) in parts.iter().enumerate() {
                tables.find_needs(file, text, parts, index, part, |module, inside| match inside {
                    "" => Some(module),
                    _ => file_named(&format!("{}.{inside}", files[module].0)),
                });
            }
        }
        let most = tables.parts.len().max(tables.names.len());
        assert!(most < IS_NAME && files.len() < 255, "the library needs wider numbers in its tables");
        tables
    }

    fn id_of(&mut self, all: &'a str, name: &'a str) -> usize {
        *self.ids.entry(name).or_insert_with(|| {
            // One of the names is only a word in a comment.
            let place = all.as_bytes().subslice_range(name.as_bytes()).map(|place| place.start);
            let place = place.or_else(|| all.find(name)).expect("the library has this word");
            self.names.push((place as u32, name.len() as u8));
            self.leads.push(vec![]);
            self.leads.len() - 1
        })
    }

    /// Notes the parts of a file and what can mean them.
    fn add(
        &mut self,
        file: usize,
        (module, lo, hi): (&str, usize, usize),
        all: &'a str,
        parts: &[Part<'a>],
        file_named: impl Fn(&str) -> Option<usize>,
    ) {
        let (text, system, first) = (&all[lo..hi], target("OS"), self.parts.len());
        let sets_arguments = ["self.args = ", "self.args: "].iter().any(|written| text.contains(written));
        self.set_arguments.extend(sets_arguments.then_some(file + 1));
        // Classes don't have what is only there on another system.
        let elsewhere = parts::other_systems(&system).iter().flat_map(|system| parts::listed(text, system));
        let elsewhere: Vec<(&str, &str)> = elsewhere.filter_map(|name| name.split_once('.')).collect();
        for (index, part) in parts.iter().enumerate() {
            let start = self.names_of_parts.len();
            let is_here = part.class.is_none_or(|class| !elsewhere.contains(&(parts[class].names[0], part.names[0])));
            // Everybody calls a method of `bytes` by another name.
            let methods = part.names.iter().filter(|_| module == "builtins.bytes").filter_map(|name| method(name));
            for (name, is_own) in part.names.iter().map(|name| (*name, true)).chain(methods.map(|name| (name.1, false)))
            {
                let id = self.id_of(all, name);
                self.names_of_parts.extend(is_own.then_some(id as u16));
                self.leads[id].extend(is_here.then_some(first + index));
            }
            let is_inside = |member: &Part| member.class == Some(index) && member.place.start < part.place.end;
            // Those of a class are next to each other.
            let inside = parts.iter().position(is_inside).map_or(0, |at| first + at);
            let methods = inside..inside + parts.iter().filter(|part| is_inside(part)).count();
            let head = text[part.place.clone()].lines().next().unwrap_or_default();
            self.parts.push(Row {
                lo: (lo + part.place.start) as u32,
                hi: (lo + part.place.end) as u32,
                file: file as u8 + 1,
                module: part.module.and_then(&file_named).map(|file| file as u8 + 1),
                class: part.class.map(|class| (first + class) as u16),
                names: (start as u16, part.names.len() as u8),
                is_if_named: part.is_if_named,
                is_class: head.starts_with("class "),
                is_of_errors: part.names.first().is_some_and(|name| OF_ERRORS.contains(name)),
                has_members: parts.iter().any(|part| part.class == Some(index)),
                methods: (methods.start as u16, methods.len() as u16),
                takes_view: module != "builtins.values" && head.contains("memoryview"),
                ..Row::default()
            });
        }
        let is_method = |part: &Part| part.class.is_some_and(|class| part.place.start < parts[class].place.end);
        let methods = parts.partition_point(|part| !is_method(part));
        self.of_files.push((first as u16, (first + methods) as u16, self.parts.len() as u16));
    }

    /// Notes what a part needs, without its methods that a program can do without.
    fn find_needs(
        &mut self,
        file: usize,
        text: &str,
        parts: &[Part],
        index: usize,
        part: &Part,
        inner: impl Fn(usize, &str) -> Option<usize>,
    ) {
        let first = self.of_files[file].0 as usize;
        let of_import = |part: &Part, row: &Row| {
            text[part.place.clone()]
                .starts_with("import ")
                .then_some(row.module)
                .flatten()
                .map(|file| file as usize - 1)
        };
        let own = self.parts[first + index].module.map_or(file, |module| module as usize - 1);
        let (mut all, mut makes_bytes, mut takes_any) = (vec![], false, false);
        let mut lo = part.place.start;
        let methods = parts[index + 1..].iter().filter(|method| method.class == Some(index));
        let methods = methods.map(|method| method.place.clone()).filter(|place| place.start < part.place.end);
        for method in methods.chain(std::iter::once(part.place.end..part.place.end)) {
            let piece = &text[std::mem::replace(&mut lo, method.end)..method.start];
            makes_bytes |= parts::makes_bytes(piece);
            // `print` calls this.
            let write = piece.contains("file=").then_some(("write", Named::ForCompiler));
            for (word, stands) in parts::needs(piece).chain(write) {
                takes_any |= word == "Any" && part.module.is_none();
                let of = match stands {
                    // Any file can have it.
                    Named::ForCompiler => None,
                    Named::Alone => Some(Some(own)),
                    // The module that a path in this file leads to. Those inside of others, like `os.path`, are
                    // there once the outer one has imported something from them.
                    Named::After(path) => Some({
                        let (name, inside) = path.split_once('.').unwrap_or((path, ""));
                        let imports =
                            parts.iter().zip(&self.parts[first..]).filter(|(part, _)| part.names.contains(&name));
                        let module = imports.filter_map(|(part, row)| of_import(part, row)).next();
                        module.map(|module| match inner(module, inside) {
                            Some(inner) if inner != module => {
                                let (lo, _, hi) = self.of_files[module];
                                let is_it = |&at: &u16| self.parts[at as usize].module == Some(inner as u8 + 1);
                                all.extend((lo..hi).find(is_it).map(usize::from));
                                inner
                            }
                            _ => module,
                        })
                    }),
                };
                let Some(&id) = self.ids.get(word) else { continue };
                for &lead in &self.leads[id] {
                    let Row { file, class, .. } = self.parts[lead];
                    // Nobody can say of which class a method is, and all know the names of the first files.
                    let is_open = class.is_some() || file <= ENUMS;
                    // The classes for the formats of a program have methods with the names of these functions.
                    if is_open || file == self.with_formats {
                        all.push(IS_NAME + id);
                    }
                    if is_open {
                        continue;
                    }
                    if of.is_none_or(|of| of == Some(file as usize - 1)) {
                        all.push(lead);
                    }
                }
            }
        }
        all.sort_unstable();
        all.dedup();
        let row = &mut self.parts[first + index];
        row.makes_bytes = file as u8 + 1 > BYTES && makes_bytes || row.module == Some(BYTES);
        row.takes_any = takes_any;
        row.needs = (self.needs.len() as u32, all.len() as u16);
        self.needs.extend(all.into_iter().map(|need| need as u16));
    }
}

impl Display for Tables<'_> {
    fn fmt(&self, to: &mut Formatter) -> Result {
        let leads = self.leads.concat();
        let mut of_names = vec![0];
        of_names.extend(self.leads.iter().scan(0, |all, leads| {
            *all += leads.len();
            Some(*all)
        }));
        let mut slots = vec![0; (2 * self.names.len()).next_power_of_two()];
        for (name, id) in &self.ids {
            let mut at = parts::mixed(name) as usize;
            while slots[at % slots.len()] != 0 {
                at += 1;
            }
            let count = slots.len();
            slots[at % count] = id + 1;
        }
        let Tables { names, parts, names_of_parts, needs, of_files, set_arguments, .. } = self;
        writeln!(to, "static NAMES: [(u32, u8); {}] = {names:?};", names.len())?;
        writeln!(to, "static SLOTS: [u16; {}] = {slots:?};", slots.len())?;
        writeln!(to, "static LEADS_OF_NAMES: [u16; {}] = {of_names:?};", of_names.len())?;
        writeln!(to, "static LEADS: [u16; {}] = {leads:?};", leads.len())?;
        writeln!(to, "static ROWS: [Row; {}] = {parts:?};", parts.len())?;
        writeln!(to, "static NAMES_OF_PARTS: [u16; {}] = {names_of_parts:?};", names_of_parts.len())?;
        writeln!(to, "static NEEDS: [u16; {}] = {needs:?};", needs.len())?;
        writeln!(to, "static PARTS_OF_FILES: [(u16, u16, u16); {}] = {of_files:?};", of_files.len())?;
        writeln!(to, "pub static SET_ARGUMENTS: [usize; {}] = {set_arguments:?};", set_arguments.len())
    }
}
