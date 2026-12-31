# Paths as the system writes them: with drives and shares on Windows, and with one root elsewhere.
import os
from pathlib import Path


def shown(text: str) -> None:
    path = Path(text)
    print(repr(text), repr(path), path.drive, path.root, path.anchor, path.parts)
    print("  ", path.name, path.stem, path.suffix, path.suffixes, path.is_absolute(), path.as_posix())
    print("  ", [str(parent) for parent in path.parents], os.path.split(text), os.path.splitroot(text))


for text in (
    "", ".", "a/b.tar.gz", "/a//b/./c", "\\a\\b", "C:a", "C:\\a\\..\\b", "c:/x", "\\\\host\\share\\a", "//host/share",
    "\\\\?\\C:\\a", "./c:a", "a/c:b", "//a", "///a", "a.", "..", "C:",
):
    shown(text)

for first, second in (("a", "b"), ("C:\\a", "\\b"), ("C:\\a", "D:b"), ("C:\\a", "c:b"), ("/a", "/b"), ("a/", "../b")):
    print(first, second, repr(Path(first) / second), repr(Path(first, second, "c")))

print(Path("A/b") == Path("a/B"), Path("A/b") < Path("a/B"), len({Path("A"), Path("a")}))
print(Path("A/b.PY").match("*.py"), Path("A/b.PY").full_match("a/*.py"), Path("A/b.PY").match("b.?y"))
print(Path("A/b/c").relative_to("A"), Path("A/b").relative_to("A/c", walk_up=True))
print(Path("A/b/c").is_relative_to("a"), Path("a/b").with_name("c.d"), Path("a/b.c").with_suffix(".e"))
for text in ("c:d", "a/b", "", ".", "a\\b"):
    try:
        print(repr(Path("x/y").with_name(text)))
    except ValueError as error:
        print("ValueError", error)
try:
    Path("A/b").relative_to("a/c")
except ValueError as error:
    print(error)

print(type(Path("a")).__name__, Path("a").absolute() == Path.cwd() / "a", Path.cwd().is_absolute())
print(os.sep, os.altsep, os.pathsep, os.curdir, os.pardir, os.extsep, os.devnull, repr(os.linesep), os.name)
