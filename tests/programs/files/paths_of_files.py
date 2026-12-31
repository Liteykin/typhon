"""`pathlib`, `glob` and `shutil` with real files."""

import glob
import os
import shutil
import tempfile
from pathlib import Path

start = Path.cwd()
room = os.path.realpath(tempfile.mkdtemp())
os.chdir(room)
base = Path("tree")
print(base.exists(), base.is_dir())
(base / "a" / "b").mkdir(parents=True)
(base / "a" / "b").mkdir(parents=True, exist_ok=True)
for action in ["mkdir", "parent", "read", "unlink", "rmdir", "iter", "file"]:
    try:
        match action:
            case "mkdir":
                (base / "a").mkdir()
            case "parent":
                (base / "x" / "y").mkdir()
            case "read":
                (base / "none.txt").read_text()
            case "unlink":
                (base / "none.txt").unlink()
            case "rmdir":
                (base / "a").rmdir()
            case "iter":
                list(base.joinpath("none").iterdir())
            case _:
                (base / "a").mkdir(exist_ok=False)
    except OSError as error:
        print(action, type(error).__name__, error)
print((base / "one.txt").write_text("one\ntwo\n"), (base / "one.txt").read_text())
for name in ["a/two.py", "a/b/three.py", "a/.hidden.py", "a/b/four.txt"]:
    (base / name).touch()
(base / "none.txt").unlink(missing_ok=True)
(base / "link").symlink_to("a")
print(
    (base / "link").is_symlink(),
    (base / "link").is_dir(),
    (base / "link").readlink(),
    (base / "link").exists(follow_symlinks=False),
)
print(sorted(path.name for path in base.iterdir()))
for pattern in [
    "*", "*.py", "**/*.py", "**", "a/*", "a/**/*.txt", "*/", "**/", "link/*", "one.txt", "none",
    "a/../one.txt", "**/b/*", "?", "[a-l]*",
]:
    print(pattern, sorted(map(str, base.glob(pattern))), sorted(map(str, base.rglob(pattern))))
    print(sorted(map(str, base.glob(pattern, recurse_symlinks=True))))
    print(
        sorted(glob.glob(f"{base}/{pattern}", recursive=True)),
        sorted(glob.glob(pattern, root_dir=base, include_hidden=True)),
    )
for bad in ["", "/a", "."]:
    try:
        print(list(base.glob(bad)))
    except (ValueError, NotImplementedError) as error:
        print(type(error).__name__, error)
print(glob.escape("a[b]*?"), glob.has_magic("a*"), glob.has_magic("a"))
print(shutil.copy(base / "one.txt", base / "copy.txt"), shutil.copy(str(base / "one.txt"), str(base / "a")))
print((base / "a" / "one.txt").read_text() == (base / "copy.txt").read_text())
print(shutil.move(base / "copy.txt", base / "moved.txt"), (base / "copy.txt").exists())
try:
    shutil.move(base / "moved.txt", base / "a")
    shutil.copy(base / "one.txt", base / "moved.txt")
    shutil.move(base / "moved.txt", base / "a")
except shutil.Error as error:
    print(error)
try:
    shutil.copyfile(base / "one.txt", base / "one.txt")
except shutil.SameFileError as error:
    print(error)
try:
    shutil.copyfile(base / "one.txt", base / "a")
except OSError as error:
    print(type(error).__name__, error)
print(shutil.copytree(base / "a", base / "c"), sorted(map(str, (base / "c").rglob("*"))))
print(
    shutil.copytree(base / "a", base / "d", ignore=shutil.ignore_patterns("*.py")),
    sorted(map(str, (base / "d").rglob("*"))),
)
for path, folders, files in (base / "a").walk():
    print(path, sorted(folders), sorted(files))
for place, folders, files in os.walk(base / "a", topdown=False):
    print(place, sorted(folders), sorted(files))
print((base / "one.txt").stat().st_size, os.stat(base / "one.txt").st_mode & 0o777, os.path.getsize(base / "one.txt"))
with os.scandir(base) as entries:
    print(sorted([(entry.name, entry.path, entry.is_dir(), entry.is_file(), entry.is_symlink()) for entry in entries]))
with (base / "one.txt").open() as file:
    print(file.readline())
with (base / "log.txt").open("a", encoding="utf-8") as file:
    print("more", file=file)
print((base / "log.txt").read_text(encoding="utf-8"), open(base / "log.txt").read())
print((base / "link").resolve().relative_to(Path.cwd()), (base / "a").samefile(base / "link"))
print((base / "log.txt").rename(base / "log2.txt"), (base / "log2.txt").replace(base / "log.txt"))
print(shutil.which("sh"), shutil.which("no-such-program"), shutil.which("sh", path="/nowhere:/bin"))
shutil.rmtree(base)
print(base.exists())
try:
    shutil.rmtree(base)
except FileNotFoundError as error:
    print(error)
os.chdir(start)
shutil.rmtree(room)
