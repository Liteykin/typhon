"""Databases of bytes in files, and dictionaries of pickles in them."""
import dbm
import dbm.dumb
import os
import shelve
import tempfile
from dataclasses import dataclass


@dataclass
class Point:
    x: int
    y: int


folder = tempfile.mkdtemp()
path = os.path.join(folder, "base")

with dbm.dumb.open(path) as base:
    base["one"] = "first"
    base[b"two"] = b"\x00\xff" * 300
    base["it's \"ä\"\n\t\\x"] = b""
    print(len(base), base["one"], base[b"one"], base["two"][:4], "one" in base, b"three" in base, base.keys())
    base["one"] = "a shorter one"
    base["two"] = "small"
    base["one"] = "x" * 600
    print(base.get("one", b"")[:3], base.get("three"), base.get("three", b"none"), base.setdefault("four", b"4"))
    print(base.pop("four"), base.pop("four", b"gone"), sorted(base), len(base.items()), len(base.values()))
    try:
        base["nothing"]
    except KeyError as error:
        print("KeyError", error)
    try:
        del base["nothing"]
    except KeyError as error:
        print("KeyError", error)
print(open(path + ".dir", "rb").read(), os.path.getsize(path + ".dat"), sorted(os.listdir(folder)))
print(dbm.whichdb(path), dbm.whichdb(os.path.join(folder, "other")), dbm.whichdb(path + ".dat"))

with dbm.open(path, "r") as again:
    print(again["it's \"ä\"\n\t\\x"], again["two"], len(again["one"]), list(again))
    for attempt in (lambda: again.update({"a": "b"}), lambda: again.reorganize(), lambda: again.clear()):
        try:
            attempt()
        except (OSError, ValueError) as error:
            print(type(error).__name__, error)
for change in (lambda: len(again), lambda: again["one"], lambda: again.keys()):
    try:
        print(change())
    except OSError as error:
        print(error)

more = dbm.open(path, "w")
more["last"] = b"end"
del more["one"]
more.reorganize()
print(os.path.getsize(path + ".dat"), more.items(), more.popitem()[0])
more.update({b"b": b"c"})
more.sync()
more.close()
more.close()
print(open(path + ".dir", "rb").read())
fresh = dbm.dumb.open(path, "n", 0o600)
print(len(fresh), oct(os.stat(path + ".dir").st_mode & 0o777), dbm.whichdb(path))
fresh.close()

for text, flag in ((os.path.join(folder, "missing"), "r"), (path + ".dat", "r")):
    try:
        dbm.open(text, flag)
    except dbm.error as error:
        print(type(error).__name__, error)
for flag in ("r", "x"):
    try:
        dbm.dumb.open(os.path.join(folder, "missing"), flag)
    except (OSError, ValueError) as error:
        print(type(error).__name__, error if isinstance(error, ValueError) else error.errno)
for start, name in ((b"SQLite format 3\0", "a"), (b"\xce\x9a\x57\x13", "b"), (b"ab", "c"), (b"abcdef", "d")):
    place = os.path.join(folder, name)
    with open(place, "wb") as file:
        file.write(start)
    print(name, dbm.whichdb(place))
