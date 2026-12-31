"""`Path` as people use it."""

import os
import shutil
import tempfile
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Source:
    path: Path
    lines: int


def count(path: Path) -> int:
    with path.open() as file:
        return sum(1 for _ in file)


def sources(root: Path, *suffixes: str) -> list[Source]:
    return [Source(path.relative_to(root), count(path)) for path in sorted(root.rglob("*")) if path.suffix in suffixes]


def find(name: str, folders: list[Path]) -> Path | None:
    for folder in folders:
        if (path := folder / name).exists():
            return path
    return None


root = Path(tempfile.mkdtemp())
try:
    (root / "src" / "deep").mkdir(parents=True)
    for index, name in enumerate(["main.py", "src/one.py", "src/deep/two.txt", "src/deep/three.py"]):
        (root / name).write_text("line\n" * (index + 1))
    for source in sources(root, ".py", ".txt"):
        print(source)
    print(find("one.py", [root, root / "src"]) == root / "src" / "one.py", find("none", [root]))
    by_suffix: dict[str, list[Path]] = {}
    for path in sorted(root.glob("**/*.*")):
        by_suffix.setdefault(path.suffix, []).append(path.relative_to(root))
    print(by_suffix)
    print({Path("a/b"), Path("a//b"), Path("a/./b")}, Path("b") > Path("a"), max(Path("x"), Path("y")))
    print(f"{Path('a') / 'b'!r:>25}|{Path('a') / 'b'!s:<6}|", repr(Path()), str(Path()), Path("~/x").name)
    for path in Path(root / "src").iterdir():
        print(path.name) if path.is_dir() else None
    try:
        (root / "none.txt").read_text()
    except FileNotFoundError as error:
        print(error.errno, error.strerror, str(error).replace(repr(str(root))[1:-1], "ROOT"))
    try:
        (root / "src").mkdir()
    except FileExistsError as error:
        print(str(error).replace(repr(str(root))[1:-1], "ROOT"))
    try:
        (root / "src").rmdir()
    except OSError as error:
        print(type(error).__name__, str(error).replace(repr(str(root))[1:-1], "ROOT").replace("66", "39"))
    print(os.path.join(root, "x") == str(root / "x"), os.fspath(root) == str(root), len(os.listdir(root)))
finally:
    shutil.rmtree(root)
print(root.exists(), Path("setup.cfg").with_suffix(".toml"), Path("/usr/bin/python3").parts, Path("a.tar.gz").suffixes)
match Path("notes.md").suffix:
    case ".md":
        print("text")
    case _:
        print("other")
print(type(Path("a")).__name__, type(Path("a")) is Path, isinstance(Path("a"), Path))
