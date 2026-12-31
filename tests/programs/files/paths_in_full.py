"""What `pathlib` does with links, names without a stem, the order of paths, and folders that are in the way."""

import os
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (OSError, ValueError) as error:
        return f"{type(error).__name__}: {error}"


n = len(sys.argv)
paths = [Path(text) for text in ("a/b", "a b", "a", "a/b/c", "/a", "", "a-b/c")]
print(sorted(paths), max(paths), min(paths))
for left, right in zip(paths, paths[1:]):
    print(left < right, left <= right, left > right, left >= right, left == right, left <= left, bytes(left))
print(Path("a").with_segments("b", "c"), Path("a\u00e9").drive == "", bytes(Path("a\u00e9")))
for text in ("a.txt", ".txt", "a.", "a.b.c", "/", "..", "a/..", "x/.hidden.py"):
    path = Path(text)
    print(repr(path.name), repr(path.stem), repr(path.suffix), path.suffixes, path.anchor)
    for change in (lambda: path.with_stem("s"), lambda: path.with_stem(""[:n]), lambda: path.with_suffix(".z"), lambda: path.with_suffix(""), lambda: path.with_name("n"), lambda: path.with_name("n/m"), lambda: path.with_suffix("z")):
        print("", said(change))

with tempfile.TemporaryDirectory() as folder:
    top = Path(folder)

    def short(of: Callable[[], object]) -> str:
        return said(of).replace("\\\\", "\\").replace(folder, "")

    file, link, lost, below = top / "file", top / "link", top / "lost", top / "below" / "deep"
    file.touch()
    link.symlink_to(file)
    lost.symlink_to("nowhere")
    (top / "folder").symlink_to(top)
    (top / "twin").hardlink_to(file)
    print((top / "twin").samefile(link), file.stat().st_nlink, link.lstat().st_size == len(str(file)))
    for path in (file, link, lost, top / "folder", top, top / "none"):
        follows = [path.exists(), path.is_file(), path.is_dir(), path.is_symlink()]
        print(path.name if path != top else "top", follows, path.exists(follow_symlinks=False), path.is_file(follow_symlinks=False), path.is_dir(follow_symlinks=False))
    for make in (below.mkdir, lambda: below.mkdir(parents=True), below.mkdir, lambda: below.mkdir(exist_ok=True), lambda: file.mkdir(exist_ok=True), lambda: (file / "x").mkdir(parents=True), lambda: file.touch(exist_ok=False), lambda: (top / "no" / "file").touch(), (top / "none").unlink, lambda: (top / "none").unlink(missing_ok=True), below.rmdir, lambda: (top / "x").hardlink_to(top / "none")):
        print(short(make))
    print(sorted(path.name for path in top.iterdir()), [str(path)[len(folder):] for path in sorted(top.glob("**/f*"))])
