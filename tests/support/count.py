"""Counts how much of Python 3.15 works on Typhon.

The list comes from CPython itself: the nodes of its syntax tree, its built-ins, the methods of its
types, and its modules with their public names. Each has a small program in this folder and counts as
supported if Typhon prints exactly the same as CPython. A name in a module counts if a program can
import it, and a module if its program works and all of its names are there. `--missing` lists what
isn't, and `--write` puts the result between the two `support` marks in a file.
"""

import argparse
import ast
import builtins
import concurrent.futures
import importlib
import os
import re
import subprocess
import sys
import tempfile
import types
import warnings
from collections.abc import Callable
from pathlib import Path

PROGRAMS = Path(__file__).resolve().parent
ROOT = PROGRAMS.parent.parent
TYPHON = os.environ.get("TYPHON", str(ROOT / "target" / "debug" / "typhon"))

# Nodes without a syntax of their own: those around a whole program, and those of old versions.
NO_SYNTAX = {"AugLoad", "AugStore", "Del", "Expression", "ExtSlice", "FunctionType", "Index", "Interactive"}
NO_SYNTAX |= {"Load", "Module", "Param", "Store", "Suite", "TypeIgnore"}
# The names that `site` adds for the interactive prompt.
FOR_THE_PROMPT = {"copyright", "credits", "exit", "help", "license", "quit"}
# Importing one of these does something, and the others are programs.
NO_IMPORT = {"antigravity": ["fly", "geohash"], "idlelib": [], "this": [], "turtledemo": []}
# The modules inside of others that Python documents.
INNER = """
    collections.abc compression.bz2 compression.gzip compression.lzma compression.zlib compression.zstd
    concurrent.futures concurrent.interpreters ctypes.util curses.ascii curses.panel curses.textpad dbm.dumb dbm.gnu
    dbm.ndbm dbm.sqlite3 email.charset email.contentmanager email.encoders email.errors email.generator email.header
    email.headerregistry email.iterators email.message email.mime.application email.mime.audio email.mime.base
    email.mime.image email.mime.message email.mime.multipart email.mime.nonmultipart email.mime.text email.parser
    email.policy email.utils encodings.idna encodings.mbcs encodings.utf_8_sig html.entities html.parser http.client
    http.cookiejar http.cookies http.server importlib.abc importlib.machinery importlib.metadata importlib.resources
    importlib.resources.abc importlib.util json.tool logging.config logging.handlers multiprocessing.connection
    multiprocessing.dummy multiprocessing.managers multiprocessing.pool multiprocessing.shared_memory
    multiprocessing.sharedctypes os.path pathlib.types profiling.sampling profiling.tracing string.templatelib
    unittest.mock urllib.error urllib.parse urllib.request urllib.response urllib.robotparser wsgiref.handlers
    wsgiref.headers wsgiref.simple_server wsgiref.types wsgiref.util wsgiref.validate xml.dom xml.dom.minidom
    xml.dom.pulldom xml.etree.ElementInclude xml.etree.ElementTree xml.parsers.expat xml.sax xml.sax.handler
    xml.sax.saxutils xml.sax.xmlreader xmlrpc.client xmlrpc.server
""".split()
TYPES = [int, float, complex, str, bytes, bytearray, list, tuple, dict, set, frozenset, range, slice, memoryview]
OPERATORS = {
    "add": "+", "sub": "-", "mul": "*", "matmul": "@", "truediv": "/", "floordiv": "//", "mod": "%",
    "pow": "**", "lshift": "<<", "rshift": ">>", "and": "&", "xor": "^", "or": "|",
}  # fmt: skip
COMPARISONS = {"lt": "<", "le": "<=", "eq": "==", "ne": "!=", "gt": ">", "ge": ">="}


def programs(name: str) -> dict[str, str]:
    """The programs in a file, by the name of what each of them tests."""
    parts = re.split(r"^# === (\S+)\n", (PROGRAMS / f"{name}.py").read_text(), flags=re.MULTILINE)
    return dict(zip(parts[1::2], parts[2::2], strict=True))


def leaves(kind: type) -> list[type]:
    below = kind.__subclasses__()
    return [leaf for one in below for leaf in leaves(one)] if below else [kind]


def syntax() -> dict[str, str | None]:
    names = {node.__name__ for node in leaves(ast.AST) if node.__module__ in ("ast", "_ast")} - NO_SYNTAX
    known = programs("syntax")
    for name in names & known.keys():
        nodes = {type(node).__name__ for node in ast.walk(ast.parse(known[name]))}
        assert name in nodes, f"the program for {name} has none"
    return {name: known.get(name) for name in names}


def built_ins() -> dict[str, str | None]:
    names = {name for name in dir(builtins) if not name.startswith("_")} - FOR_THE_PROMPT
    known = programs("built_ins")
    return {name: known.get(name) for name in names if not is_exception(name)}


def is_exception(name: str) -> bool:
    value = getattr(builtins, name)
    return isinstance(value, type) and issubclass(value, BaseException)


def exceptions() -> dict[str, str | None]:
    arguments = {
        "BaseExceptionGroup": '"no", [ValueError("a")]',
        "ExceptionGroup": '"no", [ValueError("a")]',
        "UnicodeDecodeError": '"utf-8", b"a", 0, 1, "no"',
        "UnicodeEncodeError": '"utf-8", "a", 0, 1, "no"',
        "UnicodeTranslateError": '"a", 0, 1, "no"',
    }
    return {
        name: f"try:\n    raise {name}({arguments.get(name, '"no"')})\nexcept {name} as error:\n"
        "    print(type(error).__name__, error)\n"
        for name in dir(builtins)
        if is_exception(name) and not name.startswith("_")
    }


def methods() -> dict[str, str | None]:
    lines = (PROGRAMS / "methods.txt").read_text().splitlines()
    known = dict(line.split(maxsplit=1) for line in lines)
    names = [f"{kind.__name__}.{name}" for kind in TYPES for name in dir(kind) if not name.startswith("_")]
    return {name: of_method(known[name]) if name in known else None for name in names}


def of_method(use: str) -> str:
    """The program for a use of a method. `do(xs := [1], xs.clear())` runs both, and prints `xs`."""
    if steps := re.fullmatch(r"do\((\w+) := (.*?), (\1\..*)\)", use):
        name, value, call = steps.groups()
        return f"{name} = {value}\n{call}\nprint({name})\n"
    return f"print({use})\n"


def special_methods() -> dict[str, str | None]:
    found: dict[str, str | None] = dict(programs("special_methods"))
    for name, sign in COMPARISONS.items():
        found[f"__{name}__"] = of_operator(f"__{name}__", "bool", "True", f"print(A() {sign} A())")
    for name, sign in OPERATORS.items():
        found[f"__{name}__"] = of_operator(f"__{name}__", "int", "1", f"print(A() {sign} A())")
        found[f"__r{name}__"] = of_operator(f"__r{name}__", "int", "1", f"print(5 {sign} A())")
        found[f"__i{name}__"] = of_operator(f"__i{name}__", '"A"', "self", f"a = A()\na {sign}= A()\nprint(a.n)")
    found["__divmod__"] = of_operator("__divmod__", "int", "1", "print(divmod(A(), A()))")
    found["__rdivmod__"] = of_operator("__rdivmod__", "int", "1", "print(divmod(5, A()))")
    return found


def of_operator(name: str, returns: str, value: str, use: str) -> str:
    other = "int" if name.startswith("__r") and name[3:-2] in {*OPERATORS, "divmod"} else '"A"'
    other = "object" if name in ("__eq__", "__ne__") else other
    return (
        f"class A:\n    n = 1\n\n    def {name}(self, other: {other}) -> {returns}:\n        return {value}\n\n\n{use}\n"
    )


def public_names(module: str) -> list[str] | None:
    """What a program can import from a module, unless Python doesn't have the module on this system."""
    if module in NO_IMPORT:
        return NO_IMPORT[module]
    try:
        found = importlib.import_module(module)
    except ImportError:
        return None

    def is_own(value: object) -> bool:
        return not isinstance(value, types.ModuleType) and getattr(value, "__module__", module) in (
            module,
            f"_{module}",
            None,
        )

    names = getattr(found, "__all__", None) or [name for name, value in vars(found).items() if is_own(value)]
    return sorted({name for name in names if not name.startswith("_")})


def modules() -> dict[str, list[str]]:
    """The names of each module that this Python has."""
    warnings.simplefilter("ignore")
    names = [name for name in sys.stdlib_module_names if not name.startswith("_")]
    found = {name: public_names(name) for name in sorted(names + INNER)}
    return {name: names for name, names in found.items() if names is not None}


def missing_names(module: str, names: list[str]) -> list[str]:
    """The names that a program can't import from a module."""
    missing: list[str] = []
    while names:
        done = run(TYPHON, "check", program="".join(f"from {module} import {name}\n" for name in names))
        lines = {int(line) for line in re.findall(r"program\.py:(\d+):", done.stderr.decode())}
        if not done.returncode:
            return missing
        if not lines:
            return missing + names
        missing += [name for line, name in enumerate(names, 1) if line in lines]
        names = [name for line, name in enumerate(names, 1) if line not in lines]
    return missing


def run(*command: str, program: str) -> subprocess.CompletedProcess[bytes]:
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "program.py"
        path.write_text(program)
        where = {**os.environ, "TYPHON_CACHE_DIR": "/dev/null"}
        return subprocess.run(
            [*command, path], cwd=folder, env=where, input=b"a line\n", capture_output=True, timeout=60
        )


def works(program: str | None) -> bool:
    if program is None:
        return False
    expected = run(sys.executable, program=program)
    assert expected.returncode == 0, f"Python itself fails:\n{program}"
    found = run(TYPHON, "run", program=program)
    return (found.stdout, found.returncode) == (expected.stdout, 0)


GROUPS = {
    "Syntax": syntax,
    "Built-in functions and types": built_ins,
    "Methods of built-in types": methods,
    "Exceptions": exceptions,
    "Special methods": special_methods,
}


def line(name: str, works: int, all_of_them: int) -> str:
    done = round(20 * works / all_of_them)
    return f"| {name} | `{'█' * done}{'░' * (20 - done)}` | {100 * works // all_of_them} % | {works} of {all_of_them} |"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--missing", action="store_true")
    parser.add_argument("--write", type=Path, metavar="README.md")
    args, lines = parser.parse_args(), []

    def show(title: str, works: int, all_of_them: int, missing: str) -> None:
        lines.append(line(title, works, all_of_them))
        print(lines[-1], flush=True)
        if args.missing:
            print("   ", missing)

    with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool:

        def results[T](test: Callable[[T], bool], of: dict[str, T]) -> list[str]:
            """The names of those that don't work."""
            return [name for name, it_works in zip(of, pool.map(test, of.values()), strict=True) if not it_works]

        for title, find in GROUPS.items():
            found = find()
            missing = results(works, found)
            show(title, len(found) - len(missing), len(found), " ".join(sorted(missing)))
        names = modules()
        lacks = dict(zip(names, pool.map(missing_names, names.keys(), names.values()), strict=True))
        known = programs("modules")
        broken = results(works, {name: known.get(name) for name in names if not lacks[name]})
        complete = sum(not lacks[name] for name in names) - len(broken)
        show("Modules with all of their names", complete, len(names), " ".join(broken))
        count, wrong = sum(map(len, names.values())), sum(map(len, lacks.values()))
        each = (f"{name}: {'all' if lacks[name] == names[name] else ' '.join(lacks[name])}" for name in names)
        each = "\n    ".join(text for name, text in zip(names, each, strict=True) if lacks[name])
        show("Names in modules", count - wrong, count, each)
    if args.write:
        table = "\n".join(["| | | | |", "|---|---|---|---|", *lines])
        mark = "<!-- support -->"
        before, _, after = args.write.read_text().split(mark)
        args.write.write_text(f"{before}{mark}\n{table}\n{mark}{after}")


if __name__ == "__main__":
    main()
