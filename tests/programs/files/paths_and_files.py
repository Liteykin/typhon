# Only on Unix: it uses `grp` and `pwd`, and Windows has no pipes among its files.
"""What paths do with files: kinds, owners, copies, moves and addresses."""
import grp
import os
import pwd
import tempfile
from pathlib import Path, PurePath, PurePosixPath
from pathlib.types import PathInfo

base = Path(tempfile.mkdtemp()).resolve()
os.chdir(base)


def show(text: object) -> None:
    print(str(text).replace(str(base), "BASE"))


def tree(path: Path) -> list[str]:
    return sorted(str(p.relative_to(base)) + ("@" if p.is_symlink() else "/" if p.is_dir() else "")
                  for p in path.rglob("*"))


one = base / "one.txt"
one.write_text("one\ntwo")
folder = base / "folder"
(folder / "deep").mkdir(parents=True)
(folder / "deep" / "x.bin").write_bytes(b"\0\1")
(folder / "link").symlink_to("deep")
os.mkfifo(base / "pipe")
null = Path("/dev/null")
for path in (one, folder, folder / "link", base / "pipe", null, Path("/"), base / "nothing"):
    show(f"{path} {path.is_file()} {path.is_dir()} {path.is_symlink()} {path.is_fifo()} {path.is_char_device()} "
         f"{path.is_block_device()} {path.is_socket()} {path.is_mount()} {path.is_junction()} {path.exists()}")
print((folder / "link").exists(follow_symlinks=False), (folder / "link").is_dir(follow_symlinks=False),
      one.is_file(follow_symlinks=False))
print(one.owner() == pwd.getpwuid(os.getuid()).pw_name, one.group() == grp.getgrgid(one.stat().st_gid).gr_name)
print(one.owner(follow_symlinks=False) == one.owner())
os.utime(folder / "deep", ns=(3_000_000_000, 5_000_000_000))
os.utime(folder / "link", ns=(7_000_000_000, 9_000_000_000), follow_symlinks=False)
print((folder / "link").lstat().st_mtime_ns, (folder / "link").stat().st_mtime_ns, (folder / "deep").stat().st_atime_ns)
print(repr(PurePath()), repr(PurePosixPath()), str(Path()), Path() == Path("."), Path().name == "", Path() / "a")

info = base.info
print(info, info.exists(), info.is_dir(), info.is_file(), info.is_symlink(), isinstance(info, PathInfo),
      base.info is info)
gone = Path("gone")
print(gone.info.exists(), gone.info.is_dir(), gone.info.exists(follow_symlinks=False), gone.info.is_symlink())
gone.touch()
print(gone.info.exists(), gone.exists(), Path("gone").info.exists(), Path("gone").info.is_file())
gone.unlink()
about = (folder / "link").info
print(about.is_symlink(), about.is_dir(), about.is_dir(follow_symlinks=False), about.exists(follow_symlinks=False),
      about.is_file())


def kinds(of: PathInfo) -> tuple[bool, bool]:
    return of.is_dir(), of.is_file()


print(kinds(one.info), kinds(folder.info))
two = one.copy(base / "two.txt")
show(two)
print(two.read_text(), two == base / "two.txt")
one.chmod(0o600)
three = one.copy(base / "three.txt", preserve_metadata=True)
print(oct(three.stat().st_mode & 0o777), three.stat().st_mtime == one.stat().st_mtime)
show(folder.copy(base / "again"))
print(tree(base))
show((folder / "link").copy(base / "kept", follow_symlinks=False))
print((base / "kept").is_symlink(), (base / "kept").readlink())
show(one.copy_into(folder))
show(folder.copy_into(base / "again"))
print(tree(base / "again"))
show(two.move(base / "moved.txt"))
print(two.exists(), (base / "moved.txt").read_text())
show((base / "moved.txt").move_into(folder))
print(tree(base))
for name, action in {
    "same": lambda: one.copy(one),
    "link": lambda: one.copy(os.path.join(base, "folder", "..", "one.txt")),
    "inside": lambda: folder.copy(folder / "deep" / "more"),
    "move": lambda: one.move(one),
    "none": lambda: (base / "none").copy(base / "other"),
    "empty": lambda: one.copy_into(base / "none"),
    "nameless": lambda: Path("/").copy_into(base),
}.items():
    try:
        show(action())
    except OSError as error:
        show(f"{name} {type(error).__name__} {error.errno} {error}")
    except ValueError as error:
        show(f"{name} {type(error).__name__} {error}")

show(one.as_uri())
print(Path("/a b/ä#?%.txt").as_uri(), Path.from_uri("file:///a%20b/x"), Path.from_uri("file:/y"))
print(Path.from_uri("file://localhost/z"))
for uri in ("file:a", "http://x/y", "/plain"):
    try:
        print(Path.from_uri(uri))
    except ValueError as error:
        print(type(error).__name__, error)
try:
    print(Path("a").as_uri())
except ValueError as error:
    print(type(error).__name__, error)
print(sorted(str(p) for p in Path(".").glob("**/*.TXT", case_sensitive=False)))
print(sorted(str(p) for p in Path(".").glob("*.TXT", case_sensitive=True)),
      sorted(str(p) for p in Path("folder").rglob("DEEP", case_sensitive=False)))
show(Path.cwd())
print(Path.home() == Path("~").expanduser(), Path("x").absolute() == base / "x")
os.system(f"rm -r '{base}'")
