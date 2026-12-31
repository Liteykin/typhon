"""Paths of other systems and paths that ask nobody: `PurePath`, `PurePosixPath` and `PureWindowsPath`."""
import pathlib
from pathlib import Path, PosixPath, PurePath, PurePosixPath, PureWindowsPath, UnsupportedOperation, WindowsPath


def attempt(name: str, wrong: Exception) -> None:
    print(name, type(wrong).__name__, wrong)


def about(path: PurePath) -> None:
    print(repr(path), str(path), path.as_posix(), path.parts, repr(path.drive), repr(path.root), repr(path.anchor))
    print("  ", path.name, path.stem, path.suffix, path.suffixes, path.is_absolute(), path.parent, path.parents,
          len(path.parents))
    print("  ", [str(above) for above in path.parents], bytes(path), hash(path) == hash(path.with_segments(path)))


for text in ("a/b/c.tar.gz", "/usr//lib/./x", "", ".", "/", "//net/x", "..", "a/../b", ".hidden", "a.", "a b/ä"):
    about(PurePath(text))
for text in ("a/b/c.tar.gz", "C:/Users/me/x.txt", "c:a\\b", "C:\\", "C:", "\\\\host\\share\\x\\y", "//host/share",
             "\\a", "", ".", "x:y", ".\\c:d"):
    about(PureWindowsPath(text))

w = PureWindowsPath("C:\\Users\\Me")
print(w / "x" / "y.txt", w / "D:z", w / "\\q", "e:\\" / w, w.joinpath("a", "b"), PureWindowsPath("C:a") / "C:b")
print(w == PureWindowsPath("c:/users/me"), w == PurePosixPath("C:/Users/Me"), w < PureWindowsPath("d:"), w <= w, w > w,
      w >= w)
print(w.with_name("You"), w.with_suffix(".x"), w.with_stem("s"), w.match("*/me"), w.full_match("c:/*/ME"),
      w.is_relative_to("c:/users"))
print(w.relative_to("C:/USERS"), w.is_relative_to("d:/"), PureWindowsPath("a/b").relative_to("a"),
      PureWindowsPath("/a").is_absolute())
print({w, PureWindowsPath("c:/USERS/me")}, PurePosixPath(w), Path(PureWindowsPath("a\\b"), "c"),
      PurePath(PureWindowsPath("q\\r")))
p = PurePosixPath("/a/b/c.py")
print(p / "d", "r" / PurePosixPath("s"), p.joinpath("x", "/y"), p.with_name("n"), p.with_suffix(""), p.with_stem("z"),
      p.match("b/*.py"))
print(p.relative_to("/a"), p.relative_to("/a/x", walk_up=True), p.is_relative_to("/a/b"), p.full_match("/**/*.py"),
      p < PurePosixPath("/b"))
print(isinstance(p, PurePath), isinstance(Path("a"), PurePath), isinstance(Path("a"), PosixPath),
      isinstance(w, PurePosixPath))
print(PurePosixPath("a") == PurePath("a"), Path("a") == PurePosixPath("a"), p.parents[0], p.parents[-1], p.parents[0:2],
      p.parents[1:])
print(Path("a", "b"), type(Path("a")).__name__, type(PurePath("a")).__name__, issubclass(PosixPath, Path),
      pathlib.PurePath("x"))
print(PurePosixPath("a/b") / PurePosixPath("c"), PurePosixPath("a") / Path("d"), w / PureWindowsPath("k"))
try:
    print(p < w)
except TypeError as error:
    attempt("compare", error)
try:
    print(w.relative_to("D:/"))
except ValueError as error:
    attempt("relative", error)
try:
    print(p.relative_to("/x"))
except ValueError as error:
    attempt("relative", error)
try:
    print(PureWindowsPath("").with_name("x"))
except ValueError as error:
    attempt("name", error)
try:
    print(w.with_name("a:b"))
except ValueError as error:
    attempt("name", error)
try:
    print(p.with_suffix("x"))
except ValueError as error:
    attempt("suffix", error)
try:
    print(WindowsPath("a"))
except UnsupportedOperation as error:
    attempt("windows", error)
