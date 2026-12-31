# Later: activate_stack_trampoline addaudithook base_exec_prefix base_prefix breakpointhook builtin_module_names call_tracing deactivate_stack_trampoline displayhook excepthook exec_prefix executable get_asyncgen_hooks get_coroutine_origin_tracking_depth get_lazy_imports get_lazy_imports_filter getallocatedblocks getdlopenflags getrefcount getsizeof getunicodeinternedsize is_remote_debug_enabled is_stack_trampoline_active lazy_modules meta_path modules monitoring orig_argv path path_hooks path_importer_cache prefix remote_exec set_asyncgen_hooks set_coroutine_origin_tracking_depth set_lazy_imports set_lazy_imports_filter setdlopenflags setprofile settrace thread_info unraisablehook
# Later on Windows: dllhandle
# Windows: dllhandle getwindowsversion winver
# Unix: abiflags getdlopenflags setdlopenflags
# The program and what is around it.
from io import TextIOBase, TextIOWrapper
from types import TracebackType
from typing import NamedTuple

def SysArguments() -> int: ...
def SysArgument(index: int) -> str: ...
def SysPlatform() -> str: ...
def OsVariables() -> str: ...
def IntDigits(most: int) -> int: ...
def HandledError() -> BaseException: ...
def IsHandling() -> bool: ...
def RecursionLimit() -> int: ...
def RecursionDepth() -> int: ...
def SetRecursionLimit(limit: int) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def SystemText(what: int, number: int) -> str: ...

argv: list[str] = [SysArgument(index) for index in range(SysArguments())]
stdin: TextIOWrapper = TextIOWrapper(0, "<stdin>", "r")
stdout: TextIOWrapper = TextIOWrapper(1, "<stdout>", "w")
stderr: TextIOWrapper = TextIOWrapper(2, "<stderr>", "w")
platform: str = SysPlatform()
maxsize = 9223372036854775807
maxunicode = 1114111
# What the program adds to `sys.path`. The compiler has looked there already.
_folders: list[str] = []
byteorder = "little"
version = "3.15.3 (Typhon)"
hexversion = 0x30F03F0
api_version = 1013
abiflags = ""
platlibdir = "DLLs" if platform == "win32" else "lib"
pycache_prefix: str | None = None
dont_write_bytecode = False

# Python puts these before those of its own `-W`.
def _warnoptions() -> list[str]:
    for entry in OsVariables().split("\0"):
        name, _, value = entry.partition("=")
        if (name.upper() if platform == "win32" else name) == "PYTHONWARNINGS":
            return [option for option in value.split(",") if option]
    return []

warnoptions: list[str] = _warnoptions()
copyright = (
    "Copyright (c) 2001 Python Software Foundation.\nAll Rights Reserved.\n\n"
    "Copyright (c) 2000 BeOpen.com.\nAll Rights Reserved.\n\n"
    "Copyright (c) 1995-2001 Corporation for National Research Initiatives.\nAll Rights Reserved.\n\n"
    "Copyright (c) 1991-1995 Stichting Mathematisch Centrum, Amsterdam.\nAll Rights Reserved."
)
float_repr_style = "short"

class _VersionInfo(NamedTuple):
    major: int
    minor: int
    micro: int
    releaselevel: str
    serial: int

    def __repr__(self) -> str:
        return (
            f"sys.version_info(major={self.major!r}, minor={self.minor!r}, micro={self.micro!r}, "
            f"releaselevel={self.releaselevel!r}, serial={self.serial!r})"
        )

class _WindowsFields(NamedTuple):
    major: int
    minor: int
    build: int
    platform: int
    service_pack: str

class _WindowsVersion(_WindowsFields):
    service_pack_major = 0
    service_pack_minor = 0
    suite_mask = 0
    product_type = 0
    _of_library = ""

    @property
    def platform_version(self) -> tuple[int, int, int]:
        major, minor, build = self._of_library.split(".")
        return int(major), int(minor), int(build)

    def __repr__(self) -> str:
        return (
            f"sys.getwindowsversion(major={self.major!r}, minor={self.minor!r}, build={self.build!r}, "
            f"platform={self.platform!r}, service_pack={self.service_pack!r})"
        )

def getwindowsversion() -> _WindowsVersion:
    major, minor, build, kind, pack, large, small, suites, product, *parts = SystemText(3, 0).split("\0")
    version = _WindowsVersion(int(major), int(minor), int(build), int(kind), pack)
    version.service_pack_major = int(large)
    version.service_pack_minor = int(small)
    version.suite_mask = int(suites)
    version.product_type = int(product)
    version._of_library = ".".join(parts)
    return version

winver = "3.15-arm64" if platform == "win32" and SystemText(9, 0) == "ARM64" else "3.15"

class _FloatInfo(NamedTuple):
    max: float
    max_exp: int
    max_10_exp: int
    min: float
    min_exp: int
    min_10_exp: int
    dig: int
    mant_dig: int
    epsilon: float
    radix: int
    rounds: int

    def __repr__(self) -> str:
        return (
            f"sys.float_info(max={self.max!r}, max_exp={self.max_exp!r}, max_10_exp={self.max_10_exp!r}, min={self.min!r}, min_exp={self.min_exp!r}, min_10_exp={self.min_10_exp!r}, "
            f"dig={self.dig!r}, mant_dig={self.mant_dig!r}, epsilon={self.epsilon!r}, radix={self.radix!r}, rounds={self.rounds!r})"
        )

class _IntInfo(NamedTuple):
    bits_per_digit: int
    sizeof_digit: int
    default_max_str_digits: int
    str_digits_check_threshold: int

    def __repr__(self) -> str:
        return (
            f"sys.int_info(bits_per_digit={self.bits_per_digit!r}, sizeof_digit={self.sizeof_digit!r}, "
            f"default_max_str_digits={self.default_max_str_digits!r}, str_digits_check_threshold={self.str_digits_check_threshold!r})"
        )

class _HashInfo(NamedTuple):
    width: int
    modulus: int
    inf: int
    nan: int
    imag: int
    algorithm: str
    hash_bits: int
    seed_bits: int
    cutoff: int

    def __repr__(self) -> str:
        return (
            f"sys.hash_info(width={self.width!r}, modulus={self.modulus!r}, inf={self.inf!r}, nan={self.nan!r}, imag={self.imag!r}, "
            f"algorithm={self.algorithm!r}, hash_bits={self.hash_bits!r}, seed_bits={self.seed_bits!r}, cutoff={self.cutoff!r})"
        )

version_info = _VersionInfo(3, 15, 3, "final", 0)
float_info = _FloatInfo(1.7976931348623157e308, 1024, 308, 2.2250738585072014e-308, -1021, -307, 15, 53, 2.220446049250313e-16, 2, 1)
int_info = _IntInfo(30, 4, 4300, 640)
hash_info = _HashInfo(64, 2305843009213693951, 314159, 0, 1000003, "siphash13", 64, 128, 0)

# What they are if `python3` gets nothing but the name of the program.
class _Flags(NamedTuple):
    debug: int
    inspect: int
    interactive: int
    optimize: int
    dont_write_bytecode: int
    no_user_site: int
    no_site: int
    ignore_environment: int
    verbose: int
    bytes_warning: int
    quiet: int
    hash_randomization: int
    isolated: int
    dev_mode: bool
    utf8_mode: int
    warn_default_encoding: int
    safe_path: bool
    most_digits: int

    # A program can change this one.
    @property
    def int_max_str_digits(self) -> int:
        return IntDigits(-1)

    @property
    def gil(self) -> int:
        return 1

    @property
    def thread_inherit_context(self) -> int:
        return 0

    @property
    def context_aware_warnings(self) -> int:
        return 0

    @property
    def lazy_imports(self) -> int:
        return -1

    def __repr__(self) -> str:
        return (
            f"sys.flags(debug={self.debug}, inspect={self.inspect}, interactive={self.interactive}, "
            f"optimize={self.optimize}, dont_write_bytecode={self.dont_write_bytecode}, "
            f"no_user_site={self.no_user_site}, no_site={self.no_site}, "
            f"ignore_environment={self.ignore_environment}, verbose={self.verbose}, "
            f"bytes_warning={self.bytes_warning}, quiet={self.quiet}, "
            f"hash_randomization={self.hash_randomization}, isolated={self.isolated}, dev_mode={self.dev_mode}, "
            f"utf8_mode={self.utf8_mode}, warn_default_encoding={self.warn_default_encoding}, "
            f"safe_path={self.safe_path}, int_max_str_digits={self.int_max_str_digits})"
        )

flags = _Flags(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, False, 1, 0, False, 4300)

class _Implementation:
    def __init__(self) -> None:
        self.name = "cpython"
        self.cache_tag = "cpython-315"
        self.version = version_info
        self.hexversion = 51315696
        self.supports_isolated_interpreters = True

implementation = _Implementation()

class _AbiInfo:
    def __init__(self) -> None:
        self.pointer_bits = 64
        self.free_threaded = False
        self.debug = False
        self.byteorder = "little"

    def __repr__(self) -> str:
        return "namespace(pointer_bits=64, free_threaded=False, debug=False, byteorder='little')"

abi_info = _AbiInfo()

def getdefaultencoding() -> str:
    return "utf-8"

def getfilesystemencoding() -> str:
    return "utf-8"

def getfilesystemencodeerrors() -> str:
    return "surrogatepass" if platform == "win32" else "surrogateescape"

# In millionths of a second. The system decides which thread runs, so nothing else asks for it.
_switch_interval = 5000

def getswitchinterval() -> float:
    return 1e-6 * _switch_interval

def setswitchinterval(interval: float, /) -> None:
    global _switch_interval
    if interval <= 0.0:
        raise ValueError("switch interval must be strictly positive")
    _switch_interval = min(int(interval * 1e6), 18446744073709551615)

def is_finalizing() -> bool:
    return False

# No program can set one of these two.
def gettrace() -> None:
    return None

def getprofile() -> None:
    return None

# Nobody listens to it.
def audit(event: str, /, *args: object) -> None:
    pass

_interned: dict[str, str] = {}

def intern(string: str, /) -> str:
    return _interned.setdefault(string, string)

def get_int_max_str_digits() -> int:
    return IntDigits(-1)

def set_int_max_str_digits(maxdigits: int) -> None:
    if not -(1 << 31) <= maxdigits < 1 << 31:
        raise OverflowError("Python int too large to convert to C int")
    if maxdigits != 0 and maxdigits < 640:
        raise ValueError("maxdigits must be >= 640 or 0 for unlimited")
    IntDigits(maxdigits)

# What `sys.stdout` is in a program that sets it.
_stdout: TextIOBase = stdout

def _set_stdout(file: TextIOBase) -> None:
    global _stdout
    _stdout = file

# While output goes elsewhere, `stdout` and `stderr` are other objects. The first ones have numbers
# that say how far outside they are.
_outer_stdouts: list[TextIOWrapper] = []
_outer_stderrs: list[TextIOWrapper] = []

def _replace_stdout() -> None:
    global stdout
    stdout._number = (1 << 40) + len(_outer_stdouts)
    _outer_stdouts.append(stdout)
    stdout = TextIOWrapper(1, "<stdout>", "w")

def _restore_stdout() -> None:
    global stdout
    stdout._number = -2
    stdout = _outer_stdouts.pop()
    stdout._number = 1

def _replace_stderr() -> None:
    global stderr
    stderr._number = (1 << 41) + len(_outer_stderrs)
    _outer_stderrs.append(stderr)
    stderr = TextIOWrapper(2, "<stderr>", "w")

def _restore_stderr() -> None:
    global stderr
    stderr._number = -2
    stderr = _outer_stderrs.pop()
    stderr._number = 2

def getrecursionlimit() -> int:
    return RecursionLimit()

def setrecursionlimit(limit: int) -> None:
    if not -2147483648 <= limit <= 2147483647:
        raise OverflowError("Python int too large to convert to C int")
    if limit < 1:
        raise ValueError("recursion limit must be greater or equal than 1")
    depth = RecursionDepth()
    # Python never gets deeper than its limit, so without a depth, only a higher one is certainly fine.
    RefuseLater(depth > 0 or limit >= RecursionLimit(),
                "a lower recursion limit, where an import, a class or the library can set one too, is not supported yet")
    if depth >= limit:
        raise RecursionError(
            f"cannot set the recursion limit to {limit} at the recursion depth {depth}: the limit is too low")
    SetRecursionLimit(limit)

def exception() -> BaseException | None:
    return HandledError() if IsHandling() else None

def exc_info() -> tuple[type[BaseException] | None, BaseException | None, TracebackType | None]:
    error = exception()
    if error is None:
        return None, None, None
    return type(error), error, error.__traceback__

_STANDARD = (
    "__future__ _abc _aix_support _android_support _apple_support _ast _ast_unparse _asyncio _bisect _blake2 _bz2 "
    "_codecs _codecs_cn _codecs_hk _codecs_iso2022 _codecs_jp _codecs_kr _codecs_tw _collections _collections_abc "
    "_colorize _compat_pickle _contextvars _csv _ctypes _curses _curses_panel _datetime _dbm _decimal _elementtree "
    "_frozen_importlib _frozen_importlib_external _functools _gdbm _hashlib _heapq _hmac _imp _interpchannels "
    "_interpqueues _interpreters _io _ios_support _json _locale _lsprof _lzma _markupbase _math_integer _md5 "
    "_multibytecodec _multiprocessing _opcode _opcode_metadata _operator _osx_support _overlapped _pickle _posixshmem "
    "_posixsubprocess _py_abc _py_warnings _pydatetime _pydecimal _pyio _pylong _pyrepl _queue _random "
    "_remote_debugging _scproxy _sha1 _sha2 _sha3 _signal _sitebuiltins _socket _sqlite3 _sre _ssl _stat _statistics "
    "_string _strptime _struct _suggestions _symtable _sysconfig _thread _threading_local _tkinter _tokenize "
    "_tracemalloc _types _typing _uuid _warnings _weakref _weakrefset _winapi _wmi _zoneinfo _zstd abc annotationlib "
    "antigravity argparse array ast asyncio atexit base64 bdb binascii bisect builtins bz2 cProfile calendar cmath cmd "
    "code codecs codeop collections colorsys compileall compression concurrent configparser contextlib contextvars copy "
    "copyreg csv ctypes curses dataclasses datetime dbm decimal difflib dis doctest email encodings ensurepip enum "
    "errno faulthandler fcntl filecmp fileinput fnmatch fractions ftplib functools gc genericpath getopt getpass "
    "gettext glob graphlib grp gzip hashlib heapq hmac html http idlelib imaplib importlib inspect io ipaddress "
    "itertools json keyword linecache locale logging lzma mailbox marshal math mimetypes mmap modulefinder msvcrt "
    "multiprocessing netrc nt ntpath nturl2path numbers opcode operator optparse os pathlib pdb pickle pickletools "
    "pkgutil platform plistlib poplib posix posixpath pprint profile profiling pstats pty pwd py_compile pyclbr pydoc "
    "pydoc_data pyexpat queue quopri random re readline reprlib resource rlcompleter runpy sched secrets select "
    "selectors shelve shlex shutil signal site smtplib socket socketserver sqlite3 ssl stat statistics string "
    "stringprep struct subprocess symtable sys sysconfig syslog tabnanny tarfile tempfile termios textwrap this "
    "threading time timeit tkinter token tokenize tomllib trace traceback tracemalloc tty turtle turtledemo types "
    "typing unicodedata unittest urllib uuid venv warnings wave weakref webbrowser winreg winsound wsgiref xml xmlrpc "
    "zipapp zipfile zipimport zlib zoneinfo "
)
stdlib_module_names = frozenset(_STANDARD.split())
