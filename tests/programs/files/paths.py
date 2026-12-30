"""`pathlib` without files."""

import os
from pathlib import Path

for text in [
    "", ".", "a", "a/b", "a//b/./c/", "/", "//", "///", "//a/b", "/a/b.txt", "..", "../a", "a/..",
    "./a", "a.tar.gz", ".hidden", ".hidden.txt", "a.", "a..b", "...", "/a/", "a/b/c/d.e", "~/x",
    "a b", "/..",
]:
    path = Path(text)
    print(
        repr(path),
        path,
        path.parts,
        path.name,
        path.stem,
        path.suffix,
        path.suffixes,
        repr(path.parent),
        path.root,
        path.anchor,
        path.is_absolute(),
        [str(p) for p in path.parents],
        len(path.parents),
        path.as_posix(),
    )
    for change in [".md", "", "md", "."]:
        try:
            print(repr(path.with_suffix(change)))
        except ValueError as error:
            print(error)
    for name in ["new", "", "x/y", ".", ".."]:
        try:
            print(repr(path.with_name(name)), repr(path.with_stem(name)))
        except ValueError as error:
            print(error)
base = Path("/a/b")
print(
    base / "c" / "d",
    base / "/x",
    "x" / base,
    "x" / Path("y"),
    base / Path("z"),
    base.joinpath("1", "2", Path("3")),
    Path("a", "b", Path("c")),
)
print(
    base == Path("/a//b"),
    base != Path("/a"),
    base < Path("/a/c"),
    hash(base) == hash(Path("/a/b/")),
    {base: 1}[Path("/a/b")],
)
print(sorted([Path("b"), Path("a/c"), Path("a.b"), Path("a")]))
for one, other in [
    ("/a/b/c", "/a"), ("/a/b/c", "/a/b/c"), ("a/b", "a/x"), ("a/b", "/a"), ("a", "a/b/c"), ("a", "b/.."), ("a/b", ".")
]:
    print(Path(one).is_relative_to(other))
    for walk in [False, True]:
        try:
            print(repr(Path(one).relative_to(other, walk_up=walk)))
        except ValueError as error:
            print(error)
for name, pattern in [
    ("a/b.py", "*.py"),
    ("a/b.py", "a/*.py"),
    ("/a/b.py", "/b.py"),
    ("a/b.py", "b"),
    ("/a.py", "/*.py"),
    ("a", "**"),
    ("a/b/c.py", "**/*.py"),
    ("a/b/c.py", "a/**"),
    ("a/b/c.py", "a/**/c.py"),
    ("/a", "**/a"),
    ("/x/a", "**/a"),
    ("a", "a/**"),
    (".", "**"),
    ("a/b", "*"),
    ("a/c.py", "a/**/c.py"),
]:
    print(name, pattern, Path(name).match(pattern), Path(name).full_match(pattern))
try:
    print(Path("a").match(""))
except ValueError as error:
    print(error)
print(Path.cwd() == Path(os.getcwd()), Path("x").absolute() == Path.cwd() / "x", Path.home() == Path("~").expanduser())
print(base.parents[0], base.parents[1], base.parents[-1], base in Path("/a/b/c").parents, Path("/a/b/c").parents)
try:
    base.parents[2]
except IndexError as error:
    print("index", error)
print(
    os.path.join(base, "x"),
    os.path.basename(base),
    os.path.exists(base),
    os.fspath(base),
    os.path.splitext(Path("a.b")),
    f"{base}",
    str(base) + "!",
)
