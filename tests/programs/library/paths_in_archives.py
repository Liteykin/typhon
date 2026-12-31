"""`zipfile.Path`, with folders that only the names of other entries tell about."""
import io
import os
import tempfile
import zipfile
from zipfile import Path, ZipFile

memory = io.BytesIO()
with ZipFile(memory, "w") as archive:
    archive.writestr("a.txt", "content of a\nwith caf\xe9\n")
    archive.writestr("b/c.txt", "content of c")
    archive.writestr("b/d/e.txt", "content of e")
    archive.writestr("b/f.txt", "content of f")
    archive.writestr("g/", "")
    archive.writestr("g/h//i.tar.gz", "\0\1")
    archive.writestr("j/k.bin", "content of k")
    archive.writestr("j/[x] y.txt", "odd")
    archive.writestr("n.dir/o.txt", "content of o")
    link = zipfile.ZipInfo("link")
    link.create_system = 3
    link.external_attr = 0o120777 << 16
    archive.writestr(link, "a.txt")

archive = ZipFile(memory)
print(archive.namelist())
root = Path(archive)
print(archive.namelist(), root.root is archive)
print(repr(root), root, repr(root / "b"), str(root / "b" / "c.txt"), root.joinpath("b", "d", "e.txt"), root.at == "")
print(sorted([path.at for path in root.iterdir()]), [path.name for path in (root / "b").iterdir()])
for name in ("a.txt", "b", "b/", "g", "g/h", "g/h//i.tar.gz", "n.dir", "missing", "missing/", "link"):
    path = root / name
    print(name, repr(path.at), path.exists(), path.is_dir(), path.is_file(), path.name, path.stem, path.suffix,
          path.suffixes, repr(path.parent), path.match("*.txt"))
print((root / "link").is_symlink(), (root / "a.txt").is_symlink(), (root / "b").is_symlink())
print((root / "a.txt").read_text(encoding="utf-8"), (root / "a.txt").read_bytes(), (root / "b/c.txt").read_text("ascii"))
with (root / "a.txt").open(encoding="utf-8", newline="") as text:
    print(text.readlines(), text.encoding)
with (root / "a.txt").open("rb") as data:
    print(data.read(7), data.readline())
for pattern in ("*.txt", "b/*", "**/*.txt", "**/*", "?/", "*/?.txt", "j/[[]*", "**", "b", "*", "[ab]*", "[!a]/*", "g/**/*.gz", "x["):
    print(pattern, [path.at for path in root.glob(pattern)])
print([path.at for path in root.rglob("*.txt")], [path.at for path in (root / "b").glob("*")])
print((root / "b/d/e.txt").relative_to(root / "b"), (root / "b").relative_to(root, "b", "d"), (root / "b").relative_to(root))
print(root / "b" == Path(archive, "b/"), root / "b" == root / "g", root == Path(ZipFile(memory)), root / "b" != root)
print(len({root / "b", root / "b/", root / "a.txt"}), hash(root / "b") == hash(Path(archive, "b/")))
print(archive.getinfo("b/d/"), archive.getinfo("b/d/").is_dir())


def fail(number: int) -> None:
    try:
        if number == 0:
            (root / "b").open()
        elif number == 1:
            (root / "missing").read_text()
        elif number == 2:
            (root / "missing").open("rb")
        elif number == 3:
            (root / "a.txt").iterdir()
        elif number == 4:
            root.glob("")
        elif number == 5:
            root.glob("**b")
        elif number == 6:
            print(root.filename)
        elif number == 7:
            print(root.parent)
        elif number == 8:
            archive.getinfo("x/")
        elif number == 9:
            (root / "missing").is_symlink()
    except (OSError, ValueError, TypeError, KeyError) as error:
        print(number, type(error).__name__, error)


for number in range(10):
    fail(number)


def shown(what: object) -> str:
    # A `repr` doubles the backslashes of Windows.
    return str(what).replace(repr(folder)[1:-1], "").replace(folder, "")


with tempfile.TemporaryDirectory() as folder:
    file = os.path.join(folder, "new.zip")
    with ZipFile(file, "w") as archive:
        new = Path(archive)
        with (new / "x" / "y.txt").open("w", encoding="utf-8") as text:
            print(text.write("one\ntwo \u20ac\n"))
        print(archive.namelist(), (new / "x").exists(), (new / "x").is_dir())
        with new.joinpath("x/z.bin").open("wb") as data:
            print(data.write(b"\0\xff"))
        print([path.name for path in (new / "x").iterdir()], shown(repr(archive)))
    again = Path(file, "x/y.txt")
    print(again.read_text("utf-8"), shown(again), shown(repr(again)))
    print(shown(again.filename), str(Path(file).parent) == folder, Path(file).name, Path(file).stem)
    print(shown(repr(again.root)), shown(again.parent))
    again.root.close()
    print(again.root)
