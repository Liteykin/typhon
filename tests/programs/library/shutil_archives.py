"""Archives that `shutil` makes and unpacks, and what a disk, an owner and open files have to do with it."""

import io
import logging
import os
import shutil
import sys
import tarfile
import tempfile
import zipfile

folder = tempfile.mkdtemp()
source = os.path.join(folder, "source")
os.makedirs(os.path.join(source, "deep", "empty"))
for name, text in (("a.txt", "first\n"), ("deep/b.txt", "second\n" * 1000)):
    with open(os.path.join(source, name), "w") as file:
        file.write(text)


def inside(path: str) -> list[str]:
    found: list[str] = []
    for here, folders, files in os.walk(path):
        found += [os.path.relpath(os.path.join(here, name), path) for name in folders + files]
    return sorted(found)


print(shutil.get_archive_formats())
print(shutil.get_unpack_formats())
for format in ("tar", "gztar", "bztar", "zip"):
    made = shutil.make_archive(os.path.join(folder, "out", format), format, source)
    print(os.path.relpath(made, folder), os.path.isabs(made))
    to = os.path.join(folder, "unpacked", format)
    shutil.unpack_archive(made, to)
    print(inside(to), open(os.path.join(to, "a.txt")).read().strip(), os.path.getsize(os.path.join(to, "deep", "b.txt")))
made = shutil.make_archive(os.path.join(folder, "part"), "tar", source, "deep", owner="root", group="daemon")
with tarfile.open(made) as archive:
    for entry in sorted(archive.getmembers(), key=lambda entry: entry.name):
        print(entry.name, entry.uid, entry.gid, entry.uname, entry.gname)
made = shutil.make_archive(os.path.join(folder, "part"), "zip", source, "deep")
with zipfile.ZipFile(made) as packed:
    print(sorted(packed.namelist()))
print(os.path.exists(shutil.make_archive(os.path.join(folder, "none"), "zip", source, dry_run=True)))

here = os.getcwd()
os.chdir(folder)
print(shutil.make_archive("beside", "tar", base_dir="source"))
print(os.path.basename(shutil.make_archive("x", "gztar", "source")))
os.mkdir("again")
os.chdir("again")
shutil.unpack_archive("../beside.tar", filter="data")
print(inside("."))
shutil.unpack_archive("../beside.tar", "other", "tar")
print(inside("other"))
os.chdir(here)


def unpack(path: str, to: str) -> None:
    print("unpacking", os.path.basename(path), "to", os.path.basename(to))


shutil.register_unpack_format("mine", [".mine", ".own"], unpack, description="My format")
shutil.unpack_archive(os.path.join(folder, "x.own"), folder + "/to")
print([entry for entry in shutil.get_unpack_formats() if entry[0] == "mine"])
shutil.unregister_unpack_format("mine")
shutil.unregister_archive_format("xztar")
print([name for name, _ in shutil.get_archive_formats()], len(shutil.get_unpack_formats()))


def fails(what: int) -> None:
    try:
        if what == 0:
            shutil.make_archive("a", "rar", source)
        elif what == 1:
            shutil.unpack_archive("a.rar")
        elif what == 2:
            shutil.unpack_archive("a.zip", format="rar")
        elif what == 3:
            shutil.unpack_archive(os.path.join(source, "a.txt"), folder, "zip")
        elif what == 4:
            shutil.unpack_archive(os.path.join(source, "a.txt"), folder, "tar")
        elif what == 5:
            shutil.register_unpack_format("mine", [".zip"], unpack)
        elif what == 6:
            shutil.make_archive("a", "zip", os.path.join(source, "a.txt"))
        elif what == 7:
            shutil.chown(source)
        elif what == 8:
            shutil.chown(source, "nobody-like-that")
        elif what == 9:
            shutil.chown(source, group="nobody-like-that")
        else:
            shutil.unregister_archive_format("rar")
    except (OSError, ValueError, LookupError, shutil.RegistryError) as error:
        print(what, type(error).__name__, str(error).replace(folder, "..."))


for what in range(11):
    fails(what)

disk, system = shutil.disk_usage(folder), os.statvfs(folder)
print(disk.total == system.f_blocks * system.f_frsize, disk[1] > 0, disk.free > 0, repr(disk).startswith("usage(total="))
path = os.path.join(source, "a.txt")
shutil.chown(path, os.getuid(), os.getgid())
shutil.chown(path, group=os.getgid(), follow_symlinks=False)
print(os.stat(path).st_uid == os.getuid(), shutil.COPY_BUFSIZE)

with open(path, "rb") as read, open(os.path.join(folder, "copy"), "wb") as written:
    shutil.copyfileobj(read, written)
text = io.StringIO()
with open(os.path.join(folder, "copy")) as again:
    shutil.copyfileobj(again, text, 2)
print(repr(text.getvalue()))
shutil.copyfileobj(io.StringIO("to the screen\n"), sys.stdout)


class Loud:
    def write(self, text: str) -> None:
        print("loud", text.upper())


shutil.copyfileobj(io.StringIO("some text"), Loud(), 5)
data = io.BytesIO()
shutil.copyfileobj(io.BytesIO(b"bytes" * 3), data, length=4)
print(data.getvalue())


def noted(start: str, end: str) -> None:
    print("copying", os.path.basename(start), os.path.basename(end))
    shutil.copyfile(start, end)


shutil.copytree(source, os.path.join(folder, "tree"), copy_function=noted)
print(inside(os.path.join(folder, "tree")))
shutil.copytree(source, os.path.join(folder, "tree"), False, None, shutil.copy, False, True)
print(shutil.move(os.path.join(folder, "tree"), os.path.join(folder, "moved"), copy_function=shutil.copy).endswith("moved"))
shutil.rmtree(folder)


def what_is_told() -> None:
    # What is told about an archive, and what would be done without doing it.
    told = logging.getLogger("told")
    told.setLevel(logging.INFO)
    told.addHandler(logging.StreamHandler(sys.stdout))
    with tempfile.TemporaryDirectory() as top:
        os.chdir(top)
        os.makedirs("in/sub")
        with open("in/a.txt", "w") as file:
            file.write("a")
        os.symlink("nowhere", "in/lost")
        for kind in ("zip", "tar", "gztar"):
            for is_dry in (True, False):
                made = shutil.make_archive(f"out {is_dry}/{kind}", kind, base_dir="in", dry_run=is_dry, logger=told)
                print(made, os.path.exists(made))
        try:
            shutil.unpack_archive("out False/zip.zip", "there", filter="data")
        except TypeError as error:
            print(error, os.path.exists("there"))
        shutil.unpack_archive("out False/zip.zip", "there")
        print(sorted(os.listdir("there/in")))
        os.chdir("/")


what_is_told()
