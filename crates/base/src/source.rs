//! Source files and places in them.

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, RwLock};

use crate::diff::common_parts;
use crate::{Diagnostic, Kept};

/// A range of bytes in the source file.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Span {
    pub lo: u32,
    pub hi: u32,
}

impl Span {
    pub fn new(lo: u32, hi: u32) -> Span {
        Span { lo, hi }
    }

    pub fn to(self, end: Span) -> Span {
        Span { lo: self.lo, hi: end.hi }
    }

    /// The empty span just after this one, for inserting text.
    pub fn after(self) -> Span {
        Span { lo: self.hi, hi: self.hi }
    }

    /// The empty span just before this one, for inserting text.
    pub fn before(self) -> Span {
        Span { lo: self.lo, hi: self.lo }
    }
}

/// Systems have different signals.
const SIGNALS: &str = if cfg!(target_os = "macos") {
    include_str!("library/signals/macos.py")
} else if cfg!(windows) {
    include_str!("library/signals/windows.py")
} else {
    include_str!("library/signals/linux.py")
};

/// What `os` has only on this kind of system, and the numbers that differ.
#[cfg(target_os = "macos")]
const OS: &str =
    concat!(include_str!("library/os.py"), include_str!("library/os/macos.py"), include_str!("library/os/unix.py"));
#[cfg(all(target_os = "linux", not(target_arch = "aarch64")))]
const OS: &str = concat!(
    include_str!("library/os.py"),
    include_str!("library/os/linux.py"),
    include_str!("library/os/unix.py"),
    "O_DIRECT = 0o40000\nO_DIRECTORY = 0o200000\nO_NOFOLLOW = 0o400000\nO_TMPFILE = 0o20200000\n"
);
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const OS: &str = concat!(
    include_str!("library/os.py"),
    include_str!("library/os/linux.py"),
    include_str!("library/os/unix.py"),
    "O_DIRECT = 0o200000\nO_DIRECTORY = 0o40000\nO_NOFOLLOW = 0o100000\nO_TMPFILE = 0o20040000\n"
);
#[cfg(windows)]
const OS: &str = concat!(include_str!("library/os.py"), include_str!("library/os/windows.py"));

#[cfg(target_os = "macos")]
const POSIX: &str = concat!(include_str!("library/posix.py"), include_str!("library/posix/macos.py"));
#[cfg(target_os = "linux")]
const POSIX: &str = concat!(include_str!("library/posix.py"), include_str!("library/posix/linux.py"));
#[cfg(windows)]
const POSIX: &str = include_str!("library/posix.py");

#[cfg(unix)]
const SHUTIL: &str = concat!(include_str!("library/shutil.py"), include_str!("library/shutil/unix.py"));
#[cfg(windows)]
const SHUTIL: &str = concat!(include_str!("library/shutil.py"), include_str!("library/shutil/windows.py"));

#[cfg(unix)]
const PATHLIB: &str = concat!(
    include_str!("library/pathlib.py"),
    "\nclass _OwnPath(PurePosixPath): pass\n",
    include_str!("library/pathlib/files.py"),
    include_str!("library/pathlib/unix.py")
);
#[cfg(windows)]
const PATHLIB: &str = concat!(
    include_str!("library/pathlib.py"),
    "\nclass _OwnPath(PureWindowsPath): pass\n",
    include_str!("library/pathlib/files.py"),
    include_str!("library/pathlib/windows.py")
);

#[cfg(unix)]
const LOG_HANDLERS: &str =
    concat!(include_str!("library/logging/handlers.py"), include_str!("library/logging/handlers/unix.py"));
#[cfg(windows)]
const LOG_HANDLERS: &str = include_str!("library/logging/handlers.py");

/// They also have other numbers for failures.
const ERRNO: &str =
    if cfg!(windows) { include_str!("library/errno/windows.py") } else { include_str!("library/errno/unix.py") };

/// Only some have users and groups that Python knows.
const ACCOUNTS: &str =
    if cfg!(windows) { include_str!("library/accounts/windows.py") } else { include_str!("library/accounts/unix.py") };

/// How other programs start.
const PROGRAMS: &str =
    if cfg!(windows) { include_str!("library/programs/windows.py") } else { include_str!("library/programs/unix.py") };

/// What the files of the library call the systems that have something this one doesn't.
const OTHER_SYSTEMS: &[&str] = if cfg!(target_os = "macos") {
    &["Linux", "Windows"]
} else if cfg!(windows) {
    &["macOS", "Linux", "Unix"]
} else {
    &["macOS", "Windows"]
};

/// What modules of this system don't have, by the files that others have for it.
const ELSEWHERE: &[(&str, &str)] = if cfg!(target_os = "macos") {
    &[("os", include_str!("library/os/linux.py")), ("os", include_str!("library/os/windows.py"))]
} else if cfg!(windows) {
    &[
        ("os", include_str!("library/os/unix.py")),
        ("os", include_str!("library/os/macos.py")),
        ("os", include_str!("library/os/linux.py")),
    ]
} else {
    &[("os", include_str!("library/os/macos.py")), ("os", include_str!("library/os/windows.py"))]
};

/// What Python brings along and is easiest to say in Python. A program only gets what it uses.
const LIBRARY: [(&str, &str); 218] = [
    ("builtins", include_str!("library/builtins.py")),
    ("io", include_str!("library/io.py")),
    // Nobody can import this one.
    ("builtins.functions", include_str!("library/functions.py")),
    ("builtins.bytes", include_str!("library/bytes.py")),
    ("builtins.any", include_str!("library/any.py")),
    ("builtins.values", include_str!("library/values.py")),
    ("builtins.based", include_str!("library/based.py")),
    ("builtins.enums", include_str!("library/enums.py")),
    ("builtins.checks", include_str!("library/checks.py")),
    ("builtins.formats", include_str!("library/formats.py")),
    ("builtins.expat", include_str!("library/expat.py")),
    ("builtins.mail", include_str!("library/mail.py")),
    ("builtins.mail_headers", include_str!("library/mail_headers.py")),
    ("builtins.mail_parser", include_str!("library/mail_parser.py")),
    ("builtins.sax_sources", include_str!("library/sax_sources.py")),
    ("builtins.dom", include_str!("library/dom.py")),
    ("builtins.dom_names", include_str!("library/dom_names.py")),
    ("builtins.elements", include_str!("library/elements.py")),
    ("email", include_str!("library/email.py")),
    ("email.base64mime", include_str!("library/email/base64mime.py")),
    ("email.charset", include_str!("library/email/charset.py")),
    ("email.encoders", include_str!("library/email/encoders.py")),
    ("email.errors", include_str!("library/email/errors.py")),
    ("email.feedparser", include_str!("library/email/feedparser.py")),
    ("email.generator", include_str!("library/email/generator.py")),
    ("email.header", include_str!("library/email/header.py")),
    ("email.iterators", include_str!("library/email/iterators.py")),
    ("email.message", include_str!("library/email/message.py")),
    ("email.mime", include_str!("library/email/mime.py")),
    ("email.mime.application", include_str!("library/email/mime/application.py")),
    ("email.mime.audio", include_str!("library/email/mime/audio.py")),
    ("email.mime.base", include_str!("library/email/mime/base.py")),
    ("email.mime.image", include_str!("library/email/mime/image.py")),
    ("email.mime.message", include_str!("library/email/mime/message.py")),
    ("email.mime.multipart", include_str!("library/email/mime/multipart.py")),
    ("email.mime.nonmultipart", include_str!("library/email/mime/nonmultipart.py")),
    ("email.mime.text", include_str!("library/email/mime/text.py")),
    ("email.parser", include_str!("library/email/parser.py")),
    ("email.policy", include_str!("library/email/policy.py")),
    ("email.quoprimime", include_str!("library/email/quoprimime.py")),
    ("email.utils", include_str!("library/email/utils.py")),
    ("antigravity", include_str!("library/antigravity.py")),
    ("builtins.environ", include_str!("library/environ.py")),
    ("sys", include_str!("library/sys.py")),
    ("collections", include_str!("library/collections.py")),
    ("collections.abc", include_str!("library/collections/abc.py")),
    ("copy", include_str!("library/copy.py")),
    ("copyreg", include_str!("library/copyreg.py")),
    ("contextlib", include_str!("library/contextlib.py")),
    ("array", include_str!("library/array.py")),
    ("builtins.archives", include_str!("library/archives.py")),
    ("cmd", include_str!("library/cmd.py")),
    ("codecs", include_str!("library/codecs.py")),
    ("compression", include_str!("library/compression.py")),
    ("compression.zstd", include_str!("library/compression/zstd.py")),
    ("contextvars", include_str!("library/contextvars.py")),
    ("csv", include_str!("library/csv.py")),
    ("atexit", include_str!("library/atexit.py")),
    ("builtins.streams", include_str!("library/streams.py")),
    ("builtins.wrapped", include_str!("library/wrapped.py")),
    ("builtins.system", include_str!("library/system.py")),
    ("builtins.signals", SIGNALS),
    ("builtins.accounts", ACCOUNTS),
    ("builtins.programs", PROGRAMS),
    ("builtins.languages", include_str!("library/languages.py")),
    ("builtins.moments", include_str!("library/moments.py")),
    ("builtins.contexts", include_str!("library/contexts.py")),
    ("builtins.abstract", include_str!("library/abstract.py")),
    ("builtins.protocols", include_str!("library/protocols.py")),
    ("builtins.typing", include_str!("library/typing.py")),
    ("configparser", include_str!("library/configparser.py")),
    ("dataclasses", include_str!("library/dataclasses.py")),
    ("bz2", include_str!("library/bz2.py")),
    ("calendar", include_str!("library/calendar.py")),
    ("colorsys", include_str!("library/colorsys.py")),
    ("curses", include_str!("library/curses.py")),
    ("curses.ascii", include_str!("library/curses/ascii.py")),
    ("decimal", include_str!("library/decimal.py")),
    ("encodings", include_str!("library/encodings.py")),
    ("encodings.aliases", include_str!("library/encodings/aliases.py")),
    ("faulthandler", include_str!("library/faulthandler.py")),
    ("fcntl", include_str!("library/fcntl.py")),
    ("filecmp", include_str!("library/filecmp.py")),
    ("fileinput", include_str!("library/fileinput.py")),
    ("fractions", include_str!("library/fractions.py")),
    ("functools", include_str!("library/functools.py")),
    ("argparse", include_str!("library/argparse.py")),
    ("asyncio", include_str!("library/asyncio.py")),
    ("base64", include_str!("library/base64.py")),
    ("binascii", include_str!("library/binascii.py")),
    ("bisect", include_str!("library/bisect.py")),
    ("datetime", include_str!("library/datetime.py")),
    ("dbm", include_str!("library/dbm.py")),
    ("dbm.dumb", include_str!("library/dbm/dumb.py")),
    ("difflib", include_str!("library/difflib.py")),
    ("doctest", include_str!("library/doctest.py")),
    ("fnmatch", include_str!("library/fnmatch.py")),
    ("gc", include_str!("library/gc.py")),
    ("genericpath", include_str!("library/genericpath.py")),
    ("getopt", include_str!("library/getopt.py")),
    ("getpass", include_str!("library/getpass.py")),
    ("gettext", include_str!("library/gettext.py")),
    ("glob", include_str!("library/glob.py")),
    ("graphlib", include_str!("library/graphlib.py")),
    ("grp", include_str!("library/grp.py")),
    ("gzip", include_str!("library/gzip.py")),
    ("hashlib", include_str!("library/hashlib.py")),
    ("heapq", include_str!("library/heapq.py")),
    ("hmac", include_str!("library/hmac.py")),
    ("html", include_str!("library/html.py")),
    ("html.entities", include_str!("library/html/entities.py")),
    ("html.parser", include_str!("library/html/parser.py")),
    ("http", include_str!("library/http.py")),
    ("ipaddress", include_str!("library/ipaddress.py")),
    ("itertools", include_str!("library/itertools.py")),
    ("errno", ERRNO),
    ("json", include_str!("library/json.py")),
    ("json.tool", include_str!("library/json/tool.py")),
    ("cmath", include_str!("library/cmath.py")),
    ("keyword", include_str!("library/keyword.py")),
    ("linecache", include_str!("library/linecache.py")),
    ("locale", include_str!("library/locale.py")),
    ("logging", include_str!("library/logging.py")),
    ("logging.handlers", LOG_HANDLERS),
    ("lzma", include_str!("library/lzma.py")),
    ("marshal", include_str!("library/marshal.py")),
    ("math", include_str!("library/math.py")),
    ("mimetypes", include_str!("library/mimetypes.py")),
    ("mmap", include_str!("library/mmap.py")),
    ("msvcrt", include_str!("library/msvcrt.py")),
    ("netrc", include_str!("library/netrc.py")),
    ("ntpath", include_str!("library/ntpath.py")),
    ("numbers", include_str!("library/numbers.py")),
    ("optparse", include_str!("library/optparse.py")),
    ("os", OS),
    ("pathlib", PATHLIB),
    ("pathlib.types", include_str!("library/pathlib/types.py")),
    ("pickle", include_str!("library/pickle.py")),
    ("pickletools", include_str!("library/pickletools.py")),
    ("platform", include_str!("library/platform.py")),
    ("pdb", include_str!("library/pdb.py")),
    ("plistlib", include_str!("library/plistlib.py")),
    ("posix", POSIX),
    ("posixpath", include_str!("library/posixpath.py")),
    ("pprint", include_str!("library/pprint.py")),
    ("pwd", include_str!("library/pwd.py")),
    ("pyexpat", include_str!("library/pyexpat.py")),
    ("pyexpat.errors", include_str!("library/pyexpat/errors.py")),
    ("pyexpat.model", include_str!("library/pyexpat/model.py")),
    ("queue", include_str!("library/queue.py")),
    ("quopri", include_str!("library/quopri.py")),
    ("random", include_str!("library/random.py")),
    ("re", include_str!("library/re.py")),
    ("builtins.raw", include_str!("library/raw.py")),
    ("reprlib", include_str!("library/reprlib.py")),
    ("resource", include_str!("library/resource.py")),
    ("sched", include_str!("library/sched.py")),
    ("secrets", include_str!("library/secrets.py")),
    ("select", include_str!("library/select.py")),
    ("selectors", include_str!("library/selectors.py")),
    ("shlex", include_str!("library/shlex.py")),
    ("shutil", SHUTIL),
    ("shelve", include_str!("library/shelve.py")),
    ("signal", include_str!("library/signal.py")),
    ("socket", include_str!("library/socket.py")),
    ("stat", include_str!("library/stat.py")),
    ("string", include_str!("library/string.py")),
    ("string.templatelib", include_str!("library/string/templatelib.py")),
    ("statistics", include_str!("library/statistics.py")),
    ("struct", include_str!("library/struct.py")),
    ("subprocess", include_str!("library/subprocess.py")),
    ("syslog", include_str!("library/syslog.py")),
    ("tarfile", include_str!("library/tarfile.py")),
    ("tempfile", include_str!("library/tempfile.py")),
    ("termios", include_str!("library/termios.py")),
    ("textwrap", include_str!("library/textwrap.py")),
    ("this", include_str!("library/this.py")),
    ("time", include_str!("library/time.py")),
    ("timeit", include_str!("library/timeit.py")),
    ("token", include_str!("library/token.py")),
    ("tomllib", include_str!("library/tomllib.py")),
    ("traceback", include_str!("library/traceback.py")),
    ("tty", include_str!("library/tty.py")),
    ("types", include_str!("library/types.py")),
    ("unicodedata", include_str!("library/unicodedata.py")),
    ("unittest", include_str!("library/unittest.py")),
    ("urllib", include_str!("library/urllib.py")),
    ("urllib.parse", include_str!("library/urllib/parse.py")),
    ("uuid", include_str!("library/uuid.py")),
    ("warnings", include_str!("library/warnings.py")),
    ("wave", include_str!("library/wave.py")),
    ("weakref", include_str!("library/weakref.py")),
    ("webbrowser", include_str!("library/webbrowser.py")),
    ("xml", include_str!("library/xml.py")),
    ("xml.dom", include_str!("library/xml/dom.py")),
    ("xml.dom.NodeFilter", include_str!("library/xml/dom/NodeFilter.py")),
    ("xml.dom.domreg", include_str!("library/xml/dom/domreg.py")),
    ("xml.dom.expatbuilder", include_str!("library/xml/dom/expatbuilder.py")),
    ("xml.dom.minicompat", include_str!("library/xml/dom/minicompat.py")),
    ("xml.dom.minidom", include_str!("library/xml/dom/minidom.py")),
    ("xml.dom.pulldom", include_str!("library/xml/dom/pulldom.py")),
    ("xml.dom.xmlbuilder", include_str!("library/xml/dom/xmlbuilder.py")),
    ("xml.etree", include_str!("library/xml/etree.py")),
    ("xml.etree.ElementInclude", include_str!("library/xml/etree/ElementInclude.py")),
    ("xml.etree.ElementPath", include_str!("library/xml/etree/ElementPath.py")),
    ("xml.etree.ElementTree", include_str!("library/xml/etree/ElementTree.py")),
    ("xml.parsers", include_str!("library/xml/parsers.py")),
    ("xml.sax", include_str!("library/xml/sax.py")),
    ("xml.sax._exceptions", include_str!("library/xml/sax/_exceptions.py")),
    ("xml.sax.expatreader", include_str!("library/xml/sax/expatreader.py")),
    ("xml.sax.handler", include_str!("library/xml/sax/handler.py")),
    ("xml.sax.saxutils", include_str!("library/xml/sax/saxutils.py")),
    ("xml.sax.xmlreader", include_str!("library/xml/sax/xmlreader.py")),
    ("xml.utils", include_str!("library/xml/utils.py")),
    ("zipfile", include_str!("library/zipfile.py")),
    ("zipfile._path", include_str!("library/zipfile/path.py")),
    ("zlib", include_str!("library/zlib.py")),
    ("zoneinfo", include_str!("library/zoneinfo.py")),
];

/// The module for the paths of this system, which programs know as `os.path`.
const OWN_PATHS: &str = if cfg!(windows) { "ntpath" } else { "posixpath" };

/// Modules of the library that are the same as another one.
const SAME: &[(&str, &str)] = &[
    ("compression.bz2", "bz2"),
    ("compression.gzip", "gzip"),
    ("compression.lzma", "lzma"),
    ("compression.zlib", "zlib"),
    ("os.path", OWN_PATHS),
    ("xml.parsers.expat", "pyexpat"),
    ("xml.parsers.expat.errors", "pyexpat.errors"),
    ("xml.parsers.expat.model", "pyexpat.model"),
];

/// One file of a program.
#[derive(Clone, PartialEq)]
pub struct File {
    /// Where it is, as the user would write it.
    pub path: String,
    /// The name it is imported by. Empty for the file that is run.
    pub module: String,
    /// Whether this is the `__init__.py` of a folder.
    pub is_package: bool,
    /// Its place in [`Source::padded`].
    lo: usize,
    hi: usize,
    /// If the compiler has added types to it: the length of what the user wrote. That comes after it
    /// in [`Source::padded`], because it is what everybody gets to see.
    written: Option<usize>,
}

impl File {
    /// The full name of `path` in an import with so many dots before it, seen from this file.
    /// `None` if there is no folder that far up.
    pub fn resolve(&self, dots: usize, path: &str) -> Option<String> {
        if dots == 0 {
            return Some(path.to_string());
        }
        let mut parts: Vec<&str> = self.module.split('.').filter(|part| !part.is_empty()).collect();
        // The first dot is the folder of this file, and a package is its own folder.
        parts.truncate(parts.len().checked_sub(dots - self.is_package as usize)?);
        let is_in_package = !parts.is_empty();
        parts.extend(Some(path).filter(|path| !path.is_empty()));
        is_in_package.then(|| parts.join("."))
    }
}

/// An example from a docstring that is a part of the program.
#[derive(Clone, PartialEq)]
pub struct Example {
    /// What Python calls its code in a traceback: `<doctest __main__.area[0]>`.
    pub name: String,
    /// Its lines in the file that has all examples, and where the docstring has each of them.
    pub lines: Vec<(Span, u32)>,
    /// If it shows an exception: the line that is there instead of them when the types already
    /// say that this can't work.
    pub instead: Option<Span>,
}

/// A call of `timeit` with code in a text. This code is a function of the program, in a file with
/// all of them.
#[derive(Clone)]
pub struct Timed {
    /// Where the call starts.
    pub call: u32,
    /// The name of the function, and where it starts.
    pub name: String,
    pub start: u32,
    /// The file whose names it knows, if `globals` says so.
    pub sees: Option<usize>,
    /// Why this can't be a function, and where.
    pub problem: Option<Box<Diagnostic>>,
}

/// A call of `eval`, `exec` or `compile` with code in a text, which is a file of its own.
#[derive(Clone)]
pub struct Evaluated {
    /// The whole call.
    pub call: Span,
    pub file: usize,
    /// What Python calls this file.
    pub name: String,
    /// Whether the call is in a function.
    pub is_inner: bool,
    pub is_expression: bool,
    /// The variables that the code in a function sets, and those of them that it reads before.
    pub sets: Vec<String>,
    pub reads_first: Vec<String>,
    /// Why this can't be a part of the program.
    pub problem: Option<Box<Diagnostic>>,
}

/// A part of such code that is in a text of the user.
#[derive(Clone, Copy)]
pub struct Piece {
    pub span: Span,
    /// Where it is there.
    pub place: u32,
    /// The line that Python has for it in the function that it makes itself.
    pub line: usize,
}

/// A call of a function of `struct`, which has a format as its first argument.
#[derive(Clone)]
pub struct Packed {
    /// Where the call starts.
    pub call: u32,
    pub function: &'static str,
    /// The function in the library that does the same for only this format.
    pub name: String,
    /// How many values it takes, if it packs some.
    pub values: Option<usize>,
    /// Where the format is.
    pub format: Span,
    /// Why there is no such function.
    pub problem: Option<PackedProblem>,
}

#[derive(Clone)]
pub enum PackedProblem {
    /// What Python says about this format.
    Mistake(String),
    /// What isn't supported yet, and what to write instead.
    Later { what: String, help: &'static str },
}

/// All files of a program. A place in one of them is a single number, so nothing else has
/// to know that there are several.
pub struct Source {
    /// The one that is run, then the library, then those that they import.
    files: Vec<File>,
    /// What each name in an `import` means. Some files have several, because folders can be seen
    /// from several places.
    modules: HashMap<String, usize>,
    /// The files of the library that somebody seems to import.
    wanted: Vec<usize>,
    /// Their texts, each followed by [`Source::PADDING`] zero bytes.
    padded: String,
    /// The file with the examples in the docstrings of the one that is run, if it runs them.
    examples: Option<usize>,
    /// In the order of that file.
    all_examples: Vec<Example>,
    /// What is in that file, but not in a docstring: the types that nobody could write there.
    inserted: Vec<Span>,
    /// Those that the types rule out. Only the checker finds out which these are.
    ruled_out: RwLock<Vec<usize>>,
    /// Whether something needs the part of the library for `Any`, although the program doesn't
    /// mention that. Only the checker finds that out too.
    needs_any: AtomicBool,
    /// Whether the exceptions keep their arguments, because what one looks like can change.
    needs_arguments: AtomicBool,
    /// Whether a class gets to a place that takes anything.
    needs_classes: AtomicBool,
    /// Whether a class of Python gets to a place for a `type`.
    holds_types: AtomicBool,
    kept: RwLock<Vec<Kept>>,
    /// The file with the code that `timeit` runs, if there is any in a text.
    timed_file: Option<usize>,
    timed: Vec<Timed>,
    evaluated: Vec<Evaluated>,
    /// In the order of that file.
    pieces: Vec<Piece>,
    /// The calls of the functions of `struct`.
    packed: Vec<Packed>,
    /// Where the code changes `sys.path` with a folder that was known in time, or looks for one.
    folders: Vec<u32>,
    /// The folders that the program adds. The files in them keep their paths as they are.
    added: Vec<String>,
    /// Whether a value that can be `None` may be used without a test.
    presumes: bool,
    /// For each completed file: the parts that are the same as in what the user wrote.
    common: OnceLock<Vec<Vec<Common>>>,
    /// Where the lines of [`Source::padded`] end.
    line_ends: OnceLock<Vec<u32>>,
}

/// A part of a text that is also in another one: where it starts in both, and its length.
type Common = (usize, usize, usize);

/// The text of a file, for the compiler.
pub struct Text {
    pub text: String,
    /// What the user wrote, if that isn't the same.
    pub written: Option<String>,
}

impl From<String> for Text {
    fn from(text: String) -> Text {
        Text { text, written: None }
    }
}

impl Clone for Source {
    fn clone(&self) -> Source {
        Source {
            files: self.files.clone(),
            modules: self.modules.clone(),
            wanted: self.wanted.clone(),
            padded: self.padded.clone(),
            examples: self.examples,
            all_examples: self.all_examples.clone(),
            inserted: self.inserted.clone(),
            ruled_out: RwLock::new(self.ruled_out.read().expect("nobody panics with this").clone()),
            needs_any: AtomicBool::new(self.needs_any()),
            needs_arguments: AtomicBool::new(self.needs_arguments()),
            needs_classes: AtomicBool::new(self.needs_classes()),
            holds_types: AtomicBool::new(self.holds_types()),
            kept: RwLock::new(self.kept()),
            timed_file: self.timed_file,
            timed: self.timed.clone(),
            evaluated: self.evaluated.clone(),
            pieces: self.pieces.clone(),
            packed: self.packed.clone(),
            folders: self.folders.clone(),
            added: self.added.clone(),
            presumes: self.presumes,
            common: self.common.clone(),
            line_ends: self.line_ends.clone(),
        }
    }
}

impl Source {
    /// Whether this is the same program, with the same files at the same places.
    pub fn is_same(&self, other: &Source) -> bool {
        let ruled_out = |source: &Source| source.ruled_out.read().expect("nobody panics with this").clone();
        self.padded == other.padded
            && self.files == other.files
            && self.modules == other.modules
            && self.wanted == other.wanted
            && self.presumes == other.presumes
            && self.examples == other.examples
            && self.all_examples == other.all_examples
            && self.inserted == other.inserted
            && ruled_out(self) == ruled_out(other)
    }

    /// The lexer reads 8 bytes at a time and looks a few bytes ahead. With zeros after
    /// the end, it never has to ask whether they exist.
    pub const PADDING: usize = 16;

    /// The file that is run.
    pub const MAIN: usize = 0;
    /// Python's own classes.
    pub const PRELUDE: usize = 1;
    /// Everything that has to do with files.
    pub const IO: usize = 2;
    /// Functions that every program has without an import.
    pub const FUNCTIONS: usize = 3;
    /// The methods of `bytes`, and what makes some of a text.
    pub const BYTES: usize = 4;
    /// What operators do with an `Any`.
    pub const ANY: usize = 5;
    /// Kept ranges and slices, views of bytes, and complex numbers.
    pub const VALUES: usize = 6;
    /// What classes with a built-in type as their base get from it.
    pub const BASED: usize = 7;
    /// `Enum` and the like as types.
    pub const ENUMS: usize = 8;
    /// The first file that isn't a part of the compiler, apart from the one that is run.
    pub const IMPORTED: usize = Source::PRELUDE + LIBRARY.len();

    pub fn new(path: impl Into<String>, text: impl Into<Text>) -> Source {
        let mut source = Source {
            files: vec![],
            modules: HashMap::new(),
            wanted: vec![],
            padded: String::new(),
            examples: None,
            all_examples: vec![],
            inserted: vec![],
            ruled_out: RwLock::default(),
            needs_any: AtomicBool::default(),
            needs_arguments: AtomicBool::default(),
            needs_classes: AtomicBool::default(),
            holds_types: AtomicBool::default(),
            kept: RwLock::default(),
            timed_file: None,
            timed: vec![],
            evaluated: vec![],
            pieces: vec![],
            packed: vec![],
            folders: vec![],
            added: vec![],
            presumes: false,
            common: OnceLock::new(),
            line_ends: OnceLock::new(),
        };
        let text = text.into();
        let library: usize = LIBRARY.iter().map(|(_, text)| text.len() + Source::PADDING).sum();
        let own = text.text.len() + text.written.as_ref().map_or(0, String::len) + 2 * Source::PADDING;
        source.padded.reserve_exact(own + library);
        source.add(path, "", false, &text);
        for (module, text) in LIBRARY {
            source.push("<built-in>".into(), module.to_string(), false, text);
        }
        for (name, module) in SAME {
            source.name(name, source.module(module).expect("it is a part of the library"));
        }
        source
    }

    /// The modules that come with the compiler, in the order of the alphabet.
    pub fn library_modules() -> Vec<&'static str> {
        // The parser knows what is in these.
        let others = ["abc", "collections.abc", "enum", "operator", "typing"];
        let is_open = |module: &&str| module.split('.').next() != Some("builtins");
        let own = LIBRARY.iter().chain(SAME).map(|file| file.0);
        let mut all: Vec<&str> = own.filter(is_open).chain(others).collect();
        all.sort_unstable();
        all
    }

    /// Adds a file that others import.
    pub fn add(&mut self, path: impl Into<String>, module: impl Into<String>, is_package: bool, text: &Text) {
        self.push(path.into(), module.into(), is_package, &text.text);
        if let Some(written) = &text.written {
            self.pad(written);
            self.files.last_mut().expect("it was just added").written = Some(written.len());
        }
    }

    fn push(&mut self, path: String, module: String, is_package: bool, text: &str) {
        let lo = self.padded.len();
        self.pad(text);
        self.common = OnceLock::new();
        if !module.is_empty() {
            self.modules.insert(module.clone(), self.files.len());
        }
        self.files.push(File { path, module, is_package, lo, hi: lo + text.len(), written: None });
    }

    fn pad(&mut self, text: &str) {
        self.line_ends = OnceLock::new();
        self.padded.push_str(text);
        self.padded.extend(std::iter::repeat_n('\0', Source::PADDING));
    }

    pub fn files(&self) -> &[File] {
        &self.files
    }

    /// Adds code that runs the examples in the docstrings of the file that is run. Their places
    /// count from the start of the text.
    pub fn add_examples(&mut self, text: &str, mut examples: Vec<Example>) {
        let (file, start) = (self.files.len(), self.padded.len() as u32);
        self.push("<examples>".into(), String::new(), false, text);
        for example in &mut examples {
            let spans = example.lines.iter_mut().map(|line| &mut line.0).chain(&mut example.instead);
            spans.for_each(|span| *span = Span::new(span.lo + start, span.hi + start));
        }
        (self.examples, self.all_examples) = (Some(file), examples);
    }

    /// Inserts these texts into the code of the examples. They are in its order, and only what is
    /// written in a docstring can be in the message of an error.
    pub fn insert_in_examples(&mut self, texts: &[(u32, String)]) {
        self.kept = RwLock::default();
        let Some(file) = self.examples else { return };
        let old = self.range(file).start as u32;
        let new = self.padded.len() as u32;
        let (mut text, mut done) = (String::new(), old);
        for (at, part) in texts {
            text += &self.padded[done as usize..*at as usize];
            text += part;
            done = *at;
        }
        text += &self.padded[done as usize..self.range(file).end];
        // Something can be inserted right before the end of a line, and after its start.
        let moved = |byte: u32, is_end: bool| {
            let before = texts.iter().filter(|(at, _)| *at < byte || is_end && *at == byte);
            byte - old + new + before.map(|(_, text)| text.len() as u32).sum::<u32>()
        };
        let moved_span = |span: Span| Span::new(moved(span.lo, false), moved(span.hi, true));
        let own = texts.iter().map(|(at, text)| Span::new(moved(*at, false), moved(*at, false) + text.len() as u32));
        self.inserted = self.inserted.iter().map(|&span| moved_span(span)).chain(own).collect();
        for example in &mut self.all_examples {
            let spans = example.lines.iter_mut().map(|line| &mut line.0).chain(&mut example.instead);
            spans.for_each(|span| *span = moved_span(*span));
        }
        let end = self.range(file).end as u32;
        for packed in self.packed.iter_mut().filter(|packed| (old..end).contains(&packed.call)) {
            (packed.call, packed.format) = (moved(packed.call, false), moved_span(packed.format));
        }
        self.push("<examples>".into(), String::new(), false, &text);
        self.examples = Some(self.files.len() - 1);
    }

    /// The file with the examples, if there is one.
    pub fn examples(&self) -> Option<usize> {
        self.examples
    }

    /// The example that has the line around a place, by its number, and which of its lines it is.
    pub fn example_at(&self, byte: u32) -> Option<(usize, usize)> {
        let start_of = |example: &Example| example.lines[0].0.lo;
        let index = self.all_examples.partition_point(|example| start_of(example) <= byte).checked_sub(1)?;
        let lines = &self.all_examples[index].lines;
        let line = lines.partition_point(|line| line.0.lo <= byte).checked_sub(1)?;
        (byte <= lines[line].0.hi).then_some((index, line))
    }

    pub fn example(&self, index: usize) -> &Example {
        &self.all_examples[index]
    }

    /// Adds functions to `struct` for the formats that the program has. All files after it move, so
    /// nobody can know a place in one of them before.
    pub fn add_packed(&mut self, text: &str, mut packed: Vec<Packed>) {
        let file = self.module("struct").expect("it is a part of the library");
        let (at, more) = (self.files[file].hi, text.len());
        self.line_ends = OnceLock::new();
        self.padded.insert_str(at, text);
        self.files[file].hi += more;
        for file in &mut self.files[file + 1..] {
            (file.lo, file.hi) = (file.lo + more, file.hi + more);
        }
        let moved = |byte: u32| if byte as usize >= at { byte + more as u32 } else { byte };
        let moved_span = |span: Span| Span::new(moved(span.lo), moved(span.hi));
        for example in &mut self.all_examples {
            let spans = example.lines.iter_mut().map(|line| &mut line.0).chain(&mut example.instead);
            spans.for_each(|span| *span = moved_span(*span));
        }
        for packed in &mut packed {
            (packed.call, packed.format) = (moved(packed.call), moved_span(packed.format));
        }
        self.folders.iter_mut().for_each(|at| *at = moved(*at));
        self.packed = packed;
    }

    /// The calls of the functions of `struct`.
    pub fn packed(&self) -> &[Packed] {
        &self.packed
    }

    /// Adds the code that `timeit` runs. Its places count from the start of the text.
    pub fn add_timed(&mut self, text: &str, mut timed: Vec<Timed>, mut pieces: Vec<Piece>) {
        let (file, start) = (self.files.len(), self.padded.len() as u32);
        self.push("<timeit-src>".into(), String::new(), false, text);
        timed.iter_mut().for_each(|timed| timed.start += start);
        pieces.iter_mut().for_each(|piece| piece.span = Span::new(piece.span.lo + start, piece.span.hi + start));
        self.pieces.extend(pieces);
        (self.timed_file, self.timed) = (Some(file), timed);
    }

    /// Adds the code in a text. Its places count from the start of the text.
    pub fn add_evaluated(&mut self, text: &str, call: Evaluated, pieces: Vec<Piece>) {
        let (file, start) = (self.files.len(), self.padded.len() as u32);
        self.push(call.name.clone(), String::new(), false, text);
        let moved = |span: Span| Span::new(span.lo + start, span.hi + start);
        self.pieces.extend(pieces.into_iter().map(|piece| Piece { span: moved(piece.span), ..piece }));
        self.evaluated.push(Evaluated { file, ..call });
    }

    /// The code in the text of the call that starts here.
    pub fn evaluated_by(&self, call: u32) -> Option<&Evaluated> {
        self.evaluated.iter().find(|evaluated| evaluated.call.lo == call)
    }

    /// The call whose code a file has.
    pub fn evaluated_in(&self, file: usize) -> Option<&Evaluated> {
        self.evaluated.iter().find(|evaluated| evaluated.file == file)
    }

    /// The file with that code, if there is one.
    pub fn timed_file(&self) -> Option<usize> {
        self.timed_file
    }

    /// What the call of `timeit` that starts here has in its texts, by its number.
    pub fn timed_by(&self, call: u32) -> Option<usize> {
        self.timed.iter().position(|timed| timed.call == call)
    }

    pub fn timed(&self, index: usize) -> &Timed {
        &self.timed[index]
    }

    /// The part of a text with code that has this place.
    pub fn piece_at(&self, byte: u32) -> Option<&Piece> {
        let index = self.pieces.partition_point(|piece| piece.span.lo <= byte).checked_sub(1)?;
        Some(&self.pieces[index]).filter(|piece| byte <= piece.span.hi)
    }

    /// Lets the program use values that can be `None` without a test. If one is, that fails with
    /// Python's own exception. This is for programs whose types nobody wrote down.
    pub fn presume(&mut self) {
        self.presumes = true;
    }

    /// Whether this is so at a place. Examples only show what happens, so they need no tests.
    pub fn presumes(&self, byte: u32) -> bool {
        let file = self.file_of(byte);
        self.presumes && !Source::is_library(file) || self.examples == Some(file)
    }

    /// Whether the compiler wrote a file, from what is in texts of the user.
    pub fn is_made(&self, file: usize) -> bool {
        self.examples == Some(file) || self.timed_file == Some(file) || self.evaluated_in(file).is_some()
    }

    /// Notes that an example can't work because of the types. That is what it wants to show, so
    /// nobody has to run it. Returns whether this is new, and an example that shows an exception.
    pub fn rule_out(&self, example: usize) -> bool {
        let mut all = self.ruled_out.write().expect("nobody panics with this");
        let is_new = self.all_examples[example].instead.is_some() && !all.contains(&example);
        all.extend(is_new.then_some(example));
        is_new
    }

    /// What has to be an object that gives its items one by one.
    pub fn kept(&self) -> Vec<Kept> {
        self.kept.read().expect("nobody panics with this").clone()
    }

    /// Notes something that has to be such an object when the program is read again.
    pub fn keep(&self, part: Kept) {
        let mut all = self.kept.write().expect("nobody panics with this");
        if !all.contains(&part) {
            all.push(part);
        }
    }

    /// How much the checker has found out that only helps when the program is read again.
    pub fn found(&self) -> ([bool; 4], usize) {
        let needs = [self.needs_any(), self.needs_arguments(), self.needs_classes(), self.holds_types()];
        (needs, self.kept.read().expect("nobody panics with this").len())
    }

    pub fn needs_any(&self) -> bool {
        self.needs_any.load(Ordering::Relaxed)
    }

    /// Notes that the program needs the part of the library for `Any` when it is read again.
    pub fn need_any(&self) {
        self.needs_any.store(true, Ordering::Relaxed);
    }

    pub fn needs_arguments(&self) -> bool {
        self.needs_arguments.load(Ordering::Relaxed)
    }

    /// The same for the arguments of exceptions.
    pub fn need_arguments(&self) {
        self.needs_arguments.store(true, Ordering::Relaxed);
    }

    pub fn needs_classes(&self) -> bool {
        self.needs_classes.load(Ordering::Relaxed)
    }

    /// The same for the objects that stand for classes.
    pub fn need_classes(&self) {
        self.needs_classes.store(true, Ordering::Relaxed);
    }

    pub fn holds_types(&self) -> bool {
        self.holds_types.load(Ordering::Relaxed)
    }

    /// Lets such an object stand for each `type` as well.
    pub fn hold_types(&self) {
        self.need_classes();
        self.holds_types.store(true, Ordering::Relaxed);
    }

    /// The same for all that show an exception, for somebody who looks for types.
    pub fn rule_out_all(&self) {
        (0..self.all_examples.len()).for_each(|example| _ = self.rule_out(example));
    }

    /// The lines of the file with the examples that aren't a part of the program, in its order.
    pub fn without(&self) -> Vec<Span> {
        let ruled_out = self.ruled_out.read().expect("nobody panics with this");
        let lines = |(index, example): (usize, &Example)| match example.instead {
            Some(_) if ruled_out.contains(&index) => example.lines.iter().map(|line| line.0).collect(),
            instead => Vec::from_iter(instead),
        };
        // A line ends with the `\n` after it.
        let all = self.all_examples.iter().enumerate().flat_map(lines);
        all.map(|line| Span::new(self.start_of_line(line.lo), line.hi + 1)).collect()
    }

    fn start_of_line(&self, byte: u32) -> u32 {
        self.padded[..byte as usize].rfind('\n').map_or(0, |end| end as u32 + 1)
    }

    /// Where the user wrote what is at a place. That is somewhere else for code in texts, and in a
    /// file that the compiler has completed.
    pub fn written(&self, span: Span) -> Span {
        let file = self.file_of(span.lo);
        if !self.is_made(file) {
            return self.before_types(span);
        }
        let written = |byte: u32| {
            if self.examples != Some(file) {
                return self.piece_at(byte).map(|piece| piece.place + byte - piece.span.lo);
            }
            let (index, line) = self.example_at(byte)?;
            let (line, place) = self.all_examples[index].lines[line];
            let before = self.inserted.iter().filter(|part| part.lo >= line.lo && part.lo < byte);
            Some(place + byte - line.lo - before.map(|part| part.hi.min(byte) - part.lo).sum::<u32>())
        };
        let Some(lo) = written(span.lo) else { return Span::default() };
        self.before_types(Span::new(lo, written(span.hi).unwrap_or(lo).max(lo)))
    }

    /// The same place in what the user wrote, if the compiler has completed this file. What it has
    /// added is right before what comes after it.
    pub fn before_types(&self, span: Span) -> Span {
        let file = self.file_of(span.lo);
        let File { lo, hi, written: Some(len), .. } = self.files[file] else { return span };
        if span.lo as usize > hi {
            return span;
        }
        let common = &self.common.get_or_init(|| self.files.iter().map(|file| self.common_parts(file)).collect())[file];
        let start = hi + Source::PADDING;
        let old = |byte: u32, is_end: bool| {
            let byte = byte as usize - lo;
            let next = common.partition_point(|&(_, there, _)| there < byte || there == byte && !is_end);
            // Between two parts, a start belongs to the one after it, and an end to the one before.
            let place = match next.checked_sub(1).map(|last| common[last]) {
                Some((at, there, part)) if byte <= there + part && (is_end || byte < there + part) => at + byte - there,
                Some((at, _, part)) if is_end => at + part,
                None if is_end => 0,
                _ => common.get(next).map_or(len, |part| part.0),
            };
            (start..=start + place).rev().find(|&at| self.padded.is_char_boundary(at)).unwrap_or(start) as u32
        };
        let first = old(span.lo, false);
        Span::new(first, old(span.hi, true).max(first))
    }

    fn common_parts(&self, file: &File) -> Vec<Common> {
        let Some(len) = file.written else { return vec![] };
        let start = file.hi + Source::PADDING;
        common_parts(&self.padded[start..start + len], &self.padded[file.lo..file.hi])
    }

    /// Notes that somebody seems to import a file. Then the parser doesn't have to start again
    /// when it gets there. A module that is refused there isn't read at all.
    pub fn want(&mut self, file: usize) {
        let module = &self.files[file].module;
        let is_refused = || self.is_later(file, module) || self.of_other_system(file).any(|other| other == module);
        if Source::is_library(file) && !self.wanted.contains(&file) && !is_refused() {
            self.wanted.push(file);
        }
    }

    pub fn wanted(&self) -> &[usize] {
        &self.wanted
    }

    /// The file with this name in an `import`. One of the user comes before the library.
    pub fn module(&self, name: &str) -> Option<usize> {
        self.modules.get(name).copied()
    }

    /// The name of a file's module in programs, which is another one than its own for `os.path`.
    pub fn shown_module(&self, file: usize) -> &str {
        match self.files[file].module.as_str() {
            OWN_PATHS if Source::is_library(file) => "os.path",
            module => module,
        }
    }

    /// Gives a file another name for imports, unless that means something already.
    pub fn name(&mut self, module: &str, file: usize) {
        self.modules.entry(module.to_string()).or_insert(file);
    }

    /// Notes that the parser can take the `sys.path` whose last word is at this place of a file.
    pub fn know_folder(&mut self, file: usize, at: usize) {
        self.folders.push((self.files[file].lo + at) as u32);
    }

    pub fn knows_folder(&self, at: u32) -> bool {
        self.folders.contains(&at)
    }

    pub fn add_folder(&mut self, folder: &str) {
        self.added.push(folder.to_string());
    }

    /// Which file a place is in.
    pub fn file_of(&self, byte: u32) -> usize {
        self.files.partition_point(|file| file.lo <= byte as usize).saturating_sub(1)
    }

    /// The path of the file that a place is in.
    pub fn path_of(&self, span: Span) -> &str {
        &self.files[self.file_of(span.lo)].path
    }

    /// The full path of a file, as `__file__` gives it.
    pub fn full_path(&self, file: usize) -> String {
        let path = &self.files[file].path;
        let is_own = file == Source::MAIN || self.added.iter().any(|folder| path.starts_with(folder));
        // Only modules of a program on Unix get the real names of their folders.
        let found = match () {
            _ if is_own && Path::new(path).is_absolute() => return path.clone(),
            _ if cfg!(windows) => std::path::absolute(path),
            _ if is_own => std::env::current_dir().map(|folder| folder.join(path.strip_prefix("./").unwrap_or(path))),
            _ => std::fs::canonicalize(path),
        };
        found.map_or_else(|_| path.clone(), |path| path.to_string_lossy().into_owned())
    }

    pub fn path(&self) -> &str {
        &self.files[Source::MAIN].path
    }

    /// The name that an import would have for the file that is run.
    pub fn main_module(&self) -> &str {
        let file = self.path().rsplit(['/', '\\']).next().unwrap_or_default();
        file.strip_suffix(".py").unwrap_or_default()
    }

    /// The text of the file that is run.
    pub fn text(&self) -> &str {
        self.text_of(Source::MAIN)
    }

    /// Whether a class of the library is only there as the base of others, for the type with the
    /// name that comes after the underscore.
    pub fn is_only_base(file: usize, class: &str) -> bool {
        Source::is_library(file)
            && match class.strip_prefix('_') {
                Some("OrderedDict" | "defaultdict" | "Counter" | "deque") => true,
                Some(_) => file == Source::BASED,
                None => false,
            }
    }

    /// Whether a class of the library, or the one that stands for it as a base, is one below `dict`
    /// in Python.
    pub fn is_dictionary(file: usize, class: &str) -> bool {
        match class.strip_prefix('_').unwrap_or(class) {
            "OrderedDict" | "defaultdict" | "Counter" => Source::is_library(file),
            "dict" => file == Source::VALUES,
            _ => false,
        }
    }

    /// Whether Python has something in a file of the library, and Typhon doesn't. Such a file
    /// starts with a list, where `f(x)` is the parameter `x` of `f`.
    pub fn is_later(&self, file: usize, name: &str) -> bool {
        let kinds: &[&str] = if cfg!(windows) { &["Later", "Later on Windows"] } else { &["Later"] };
        Source::is_library(file) && kinds.iter().any(|kind| self.listed(file, kind).any(|later| later == name))
    }

    /// What a file of the library has that Python only knows on another system. If all of it is
    /// from there, that is the name of the module.
    pub fn of_other_system(&self, file: usize) -> impl Iterator<Item = &str> {
        OTHER_SYSTEMS.iter().flat_map(move |system| self.listed(file, system))
    }

    /// Whether a file that only another system has for this module defines a name.
    pub fn is_elsewhere(&self, file: usize, name: &str) -> bool {
        let defines = |line: &str| {
            let start = line.strip_prefix("def ").or(line.strip_prefix("class ")).unwrap_or(line);
            start.strip_prefix(name).is_some_and(|rest| rest.starts_with([' ', '(', ':', '[']))
        };
        let module = &self.files[file].module;
        ELSEWHERE.iter().any(|(of, text)| of == module && text.lines().any(defines))
    }

    /// The names after `# kind:` in the first lines of a file.
    fn listed(&self, file: usize, kind: &'static str) -> impl Iterator<Item = &str> {
        let lines = self.text_of(file).lines().take_while(|line| line.starts_with("# "));
        lines
            .filter_map(move |line| line[2..].strip_prefix(kind)?.strip_prefix(": "))
            .flat_map(|names| names.split(' '))
    }

    /// All of a file of the library, whatever the program needs of it.
    pub fn library_text(file: usize) -> &'static str {
        LIBRARY[file - Source::PRELUDE].1
    }

    pub fn text_of(&self, file: usize) -> &str {
        &self.padded[self.range(file)]
    }

    /// The text of a file as the user wrote it.
    pub fn written_text(&self, file: usize) -> &str {
        let File { hi, written, .. } = self.files[file];
        written.map_or(self.text_of(file), |len| &self.padded[hi + Source::PADDING..][..len])
    }

    /// The text around a place, which can be what the user wrote or what the compiler made of it.
    fn range_at(&self, byte: usize) -> Range<usize> {
        let File { lo, hi, written, .. } = self.files[self.file_of(byte as u32)];
        match written {
            Some(len) if byte > hi => hi + Source::PADDING..hi + Source::PADDING + len,
            _ => lo..hi,
        }
    }

    /// Where a file is in [`Source::padded`].
    pub fn range(&self, file: usize) -> Range<usize> {
        self.files[file].lo..self.files[file].hi
    }

    /// Whether Python has what is in a file without an import. Its functions aren't in a traceback.
    pub fn is_everywhere(file: usize) -> bool {
        matches!(file, Source::FUNCTIONS..=Source::ENUMS)
    }

    pub fn is_library(file: usize) -> bool {
        (Source::PRELUDE..Source::IMPORTED).contains(&file)
    }

    /// A place in the library, for code that nobody wrote and that isn't to blame for anything.
    pub fn nowhere(&self) -> Span {
        let at = self.files[Source::VALUES].lo as u32;
        Span::new(at, at)
    }

    /// Whether a place is in code that comes with the compiler.
    pub fn is_built_in(&self, span: Span) -> bool {
        Source::is_library(self.file_of(span.lo))
    }

    pub fn padded(&self) -> &str {
        &self.padded
    }

    pub fn snippet(&self, span: Span) -> &str {
        &self.padded[span.lo as usize..span.hi as usize]
    }

    /// Everything that follows a place.
    pub fn text_after(&self, at: u32) -> &str {
        &self.padded[at as usize..]
    }

    /// The line number in its file, counted from 1, and the byte where that line starts.
    pub fn line_at(&self, byte: u32) -> (usize, usize) {
        let Range { start, end } = self.range_at(byte as usize);
        let ends = self.line_ends.get_or_init(|| {
            let bytes = self.padded.bytes().zip(0..);
            bytes.filter(|&(byte, _)| byte == b'\n').map(|(_, at)| at).collect()
        });
        let before = |place: usize| ends.partition_point(|&at| (at as usize) < place);
        let (first, last) = (before(start), before((byte as usize).min(end)));
        let number = last - first + 1;
        (number, if number > 1 { ends[last - 1] as usize + 1 } else { start })
    }

    /// Where each line of a file starts.
    pub fn line_starts(&self, file: usize) -> Vec<u32> {
        let start = self.range(file).start as u32;
        let breaks = self.text_of(file).bytes().zip(start + 1..).filter(|&(byte, _)| byte == b'\n');
        std::iter::once(start).chain(breaks.map(|(_, next)| next)).collect()
    }

    /// The line that starts at this byte.
    pub fn line_text(&self, start: usize) -> &str {
        let end = self.range_at(start).end;
        self.padded[start..end].split('\n').next().unwrap_or("").trim_end_matches('\r')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_go_up() {
        let mut source = Source::new("main.py", String::new());
        source.add("a/b/__init__.py", "a.b", true, &"".to_string().into());
        source.add("a/b/c.py", "a.b.c", false, &"".to_string().into());
        let from = |file: usize, dots, path| source.files()[file].resolve(dots, path);
        assert_eq!(from(0, 0, "x.y").as_deref(), Some("x.y"));
        assert_eq!(from(0, 1, "x"), None);
        let [one, two] = [Source::IMPORTED, Source::IMPORTED + 1];
        assert_eq!([from(one, 1, ""), from(two, 1, "")], [Some("a.b".into()), Some("a.b".into())]);
        assert_eq!([from(one, 2, "x"), from(two, 2, "x")], [Some("a.x".into()), Some("a.x".into())]);
        assert_eq!([from(two, 3, "x"), from(two, 4, "x")], [None, None]);
    }

    #[test]
    fn places_know_their_file() {
        let mut source = Source::new("main.py", "a\nb".to_string());
        source.add("one.py", "one", false, &"".to_string().into());
        source.add("two/__init__.py", "two", true, &"x = 1\n\ny = 2\n".to_string().into());
        let [one, two] = [Source::IMPORTED, Source::IMPORTED + 1];
        assert_eq!([source.module("one"), source.module("two"), source.module("")], [Some(one), Some(two), None]);
        let start = source.range(two).start as u32;
        assert_eq!([0, 3, start - 1, start, start + 14].map(|at| source.file_of(at)), [0, 0, one, two, two]);
        assert_eq!(source.line_at(start + 9), (3, start as usize + 7));
        assert_eq!(source.line_text(start as usize + 7), "y = 2");
        assert_eq!(source.line_at(2), (2, 2));
        assert!(source.is_built_in(Span::new(source.range(1).start as u32, 0)));
    }
}
