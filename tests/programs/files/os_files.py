"""The modules `os`, `os.path` and `string`."""

import os
import string
import tempfile
import time
from os import path
from os.path import join as j

print(
    os.path.join("a", "b", "/c", "d/", "e"),
    os.path.join(""),
    j("a", "", "b"),
    path.join("a/", "b"),
    os.path.join("", "a"),
)


def relative(path: str, start: str = os.curdir) -> str:
    try:
        return os.path.relpath(path, start)
    except ValueError as error:
        return str(error)


for p in [
    "", "/", "//", "///", "a", "/a", "a/", "a/b", "a//b", "//a/b//", "/a/b.c.d", ".bashrc", "a/.b",
    "a/..b", "a/...", "x.", "x..y", "a.b/c", ".a.b", "a/../b", "../..", "/../a", "a/./b/", "./",
    "..", "//a/../..", "///x", "~", "~/x", "~x",
]:
    print(
        repr(p),
        os.path.split(p),
        os.path.splitext(p),
        repr(os.path.basename(p)),
        repr(os.path.dirname(p)),
        path.normpath(p),
        path.isabs(p),
    )
    if p:
        print(relative(p, "/usr/lib"), relative(p), relative(p, "a/c"))
    print(
        os.path.abspath(p) == os.getcwd(),
        os.path.exists(p),
        os.path.isdir(p),
        os.path.isfile(p),
        os.path.islink(p),
        os.path.lexists(p),
    )
    if p != "~x":
        print(os.path.expanduser(p))
print(
    os.getcwd() == os.path.abspath("."), os.name, os.sep, repr(os.linesep), os.curdir, os.pardir, os.pathsep, os.devnull
)
HOME = "HOME" if os.name == "posix" else "USERPROFILE"
print(
    os.environ[HOME],
    os.environ.get("NOPE"),
    os.environ.get("NOPE", "x"),
    os.getenv(HOME),
    os.getenv("NOPE", "y"),
    os.getenv("NOPE"),
)
print(HOME in os.environ, len(os.environ) > 3)
os.environ["NOPE"] = "z"
print(os.getenv("NOPE"), os.getpid() > 0, os.cpu_count())
# Others can run this at the same time.
root = os.path.join(tempfile.gettempdir(), f"typhon-os-{os.getpid()}")
os.mkdir(root)
os.chdir(root)
base = "tmp_test"
os.makedirs(base + "/x/y/z")
os.makedirs(base + "/x/y/z", exist_ok=True)
os.makedirs(os.path.join(base, "w", "."), exist_ok=True)
for name in ["b.txt", "a.txt", "x/c.txt", "x/y/ü.txt"]:
    with open(os.path.join(base, name), "w") as f:
        f.write(name * 3)
print(sorted(os.listdir(base)), sorted(os.listdir(base + "/x")), os.listdir(base + "/x/y/z"), len(os.listdir()) > 0)
print(
    os.path.getsize(base + "/x/y/ü.txt"),
    os.path.isfile(base + "/a.txt"),
    os.path.isdir(base + "/x"),
    os.path.exists(base + "/no"),
)

for folder, folders, files in os.walk(base):
    folders.sort()
    print(folder, folders, sorted(files))
for folder, folders, files in os.walk(base):
    if "x" in folders:
        folders.remove("x")
    print(folder, folders, sorted(files))
os.rename(base + "/a.txt", base + "/d.txt")
os.replace(base + "/d.txt", base + "/b.txt")
print(sorted(os.listdir(base)), open(base + "/b.txt").read())


def attempt(what: int) -> None:
    try:
        if what == 0:
            os.remove(base + "/nope")
        elif what == 1:
            os.mkdir(base)
        elif what == 2:
            os.rmdir(base)
        elif what == 3:
            print(os.listdir(base + "/it's"))
        elif what == 4:
            os.rename("no", "x'y")
        elif what == 5:
            print(os.path.getsize("no"))
        elif what == 6:
            os.makedirs(base + "/x/y")
        elif what == 7:
            os.makedirs("")
        elif what == 8:
            os.chdir(base + "/b.txt")
        elif what == 9:
            os.mkdir("a\0b")
        elif what == 10:
            os.replace("a", "a\0b")
        elif what == 11:
            print(os.path.exists("a\0b"), os.path.getsize("a\0b"))
        elif what == 12:
            print(open("nope\n.txt"))
        elif what == 13:
            os.rmdir(base + "/b.txt")
    except OSError as error:
        print(type(error).__name__, error, repr(error))
    except ValueError as error:
        print(type(error).__name__, error)


for what in range(14):
    attempt(what)
os.remove(base + "/b.txt")
os.unlink(base + "/x/c.txt")
os.unlink(base + "/x/y/ü.txt")
os.rmdir(base + "/w")
os.chdir(base)
print(os.path.basename(os.getcwd()), os.listdir())
os.chdir("..")
os.removedirs(base + "/x/y/z")
print(os.path.exists(base))
os.chdir("/")
os.rmdir(root)
print(string.ascii_letters, string.digits, repr(string.whitespace), string.punctuation, repr(string.printable))
print(string.capwords("hello  big\tworld "), repr(string.capwords(" a-b c-d", "-")), string.capwords("x y", None))
