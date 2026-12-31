//! Joins the files of Python's library for the system that Typhon is built for. Each program has all of
//! them, so none of this is left to do when one is compiled.

use std::env::var;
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

/// The zero bytes after each text, as in `Source::PADDING`.
const PADDING: usize = 16;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/library");
    let (mut all, mut files) = (String::new(), String::new());
    for module in MODULES.split(' ') {
        let lo = all.len();
        all += &text_of(module);
        files += &format!("({module:?}, {lo}, {}), ", all.len());
        all.extend(std::iter::repeat_n('\0', PADDING));
    }
    let folder = var("OUT_DIR").expect("Cargo sets it");
    let write = |name: &str, text: &str| fs::write(Path::new(&folder).join(name), text).expect("there is room");
    write("library.py", &all);
    write("files.rs", &format!("[{files}]"));
}

/// The text of a module. Some consist of several files, because systems and processors differ. This looks
/// at those that the compiler is built for, which don't have to be the ones that build it.
fn text_of(module: &str) -> String {
    let [system, processor] =
        ["OS", "ARCH"].map(|what| var(format!("CARGO_CFG_TARGET_{what}")).expect("Cargo sets it"));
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
