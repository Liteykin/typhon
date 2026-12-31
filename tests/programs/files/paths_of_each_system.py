"""What paths do in another way on each system: copies, moves, addresses and owners."""
import os
import tempfile
from pathlib import Path, PosixPath, UnsupportedOperation, WindowsPath

LONG_AGO = 1_000_000_000_000_000_000

with tempfile.TemporaryDirectory() as name:
    base = Path(name).resolve()
    source = base / "a.txt"
    source.write_text("one")
    os.utime(source, ns=(LONG_AGO, LONG_AGO))
    for keeps in (False, True):
        copy = source.copy(base / f"{keeps}.txt", preserve_metadata=keeps)
        print(copy.name, copy.read_text(), copy.stat().st_mtime_ns == LONG_AGO)
    (base / "folder" / "inner").mkdir(parents=True)
    source.copy_into(base / "folder" / "inner")
    print(sorted([path.relative_to(base).as_posix() for path in (base / "folder").copy(base / "other").rglob("*")]))
    # The name of the file isn't in all of these failures.
    os.link(source, base / "same.txt")
    for start, end in ((source, base / "same.txt"), (base / "none", base / "x"), (source, base / "no" / "x")):
        try:
            print(start.copy(end))
        except OSError as error:
            print(type(error).__name__, error.errno, error.filename is None)
    print((base / "other").move_into(base / "folder").relative_to(base).as_posix(), (base / "other").exists())
    print(source.move(base / "b.txt").name, source.exists())
    (base / "a.txt").write_text("new")
    (base / "a.txt").move(base / "b.txt")
    print((base / "b.txt").read_text(), sorted(os.listdir(base)))

    print([path.name for path in base.glob("FOLDER", case_sensitive=False)])
    print(sorted([path.name for path in base.glob("*.TXT", case_sensitive=False)]))
    print(list(base.glob("*.TXT", case_sensitive=True)))
    print([path.relative_to(base).as_posix() for path in base.glob("folder/inner/*.txt")])
    print(base.info, base.info.is_dir(), base.is_junction(), base.is_mount(), Path(base.anchor).is_mount())
    print(Path.from_uri(base.as_uri()) == base, base.as_uri().startswith("file:///"), base.as_uri().endswith("/"))
    for ask in (base.owner, base.group):
        try:
            print(len(ask()) > 0)
        except UnsupportedOperation as wrong:
            print(wrong)
    (base / "b.txt").chmod(0o444)
    print(oct((base / "b.txt").stat().st_mode))
    (base / "b.txt").chmod(0o666)

for text in ("file:///c:/a%20b", "file:/c|/x", "file://localhost/etc/x", "file://server/share/x", "file:x", "http://a/b",
             "file:////server/x"):
    try:
        print(text, repr(Path.from_uri(text)))
    except ValueError as wrong:
        print(text, wrong)
for text in ("c:/a b", "//server/share/a#b", "/a/ä", "//?/c:/x", "a"):
    try:
        print(text, Path(text).as_uri())
    except ValueError as wrong:
        print(text, wrong)
print(Path("a").absolute() == Path.cwd() / "a", Path("/a").absolute().root)
print(isinstance(Path("a"), PosixPath), isinstance(Path("a"), WindowsPath))
for make in (PosixPath, WindowsPath):
    try:
        print(make("a/b").parts)
    except UnsupportedOperation as wrong:
        print(wrong)
