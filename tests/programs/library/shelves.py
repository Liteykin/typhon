"""Shelves: dictionaries whose values are pickles in a dictionary of bytes or in a file."""
import datetime
import dbm.dumb
import os
import shelve
import tempfile
from shelve import Shelf

kept: dict[bytes, bytes] = {}
shelf = Shelf(kept)
print(len(shelf), "a" in shelf, shelf.writeback, shelf.keyencoding)
shelf["a"] = [1, 2, 3]
shelf["b"] = {"x": (1.5, None), "y": (2.5, True)}
shelf["\u00e4"] = datetime.date(2024, 2, 29)
print(sorted(kept), shelf["a"], shelf["b"], shelf["\u00e4"])
print(sorted(shelf), sorted(shelf.keys()), len(shelf), "b" in shelf, "c" in shelf)
print([(key, value) for key, value in shelf.items()], list(shelf.values()))
print(shelf.get("a"), shelf.get("c"), shelf.get("c", 7), shelf.setdefault("d", "new"), shelf.setdefault("d", "other"))
# A change of a value that isn't kept goes away.
shelf["a"].append(4)
print(shelf["a"], shelf.pop("a"), shelf.pop("a", "gone"), "a" in shelf)
for name in ("a", "zz"):
    try:
        print(shelf[name])
    except KeyError as error:
        print(type(error).__name__, error)
    try:
        del shelf[name]
    except KeyError as error:
        print(type(error).__name__, error)
shelf.update({"e": 1, "f": 2})
del shelf["e"]
print(sorted(shelf))
shelf.close()
shelf.close()
try:
    print(shelf["f"])
except ValueError as error:
    print(error)

with Shelf(kept, writeback=True) as shelf:
    shelf["list"] = [1]
    shelf["list"].append(2)
    print(shelf["list"], shelf.cache)
    shelf.sync()
    print(shelf.cache)
    shelf["list"].append(3)
with Shelf(kept, protocol=2, keyencoding="utf-16-le") as shelf:
    shelf["k"] = 5
    print(sorted(kept)[-1], kept[b"k\0"])
    print(len(shelf))
with Shelf(kept) as shelf:
    print(shelf["list"])
    key, value = shelf.popitem()
    print(key, value, len(shelf))
    shelf.clear()
    print(len(shelf), kept)
    try:
        shelf.popitem()
    except KeyError as error:
        print(type(error).__name__)

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "things")
    dbm.dumb.open(path).close()
    with shelve.open(path, "w") as things:
        things["one"] = {"list": [1, 2]}
        things["two"] = "text"
    with shelve.open(path, "r") as things:
        print(sorted(things.items()))
        print(things["one"]["list"])
    with shelve.open(path, "w", writeback=True) as things:
        things["one"]["list"].append(3)
        del things["two"]
    for flag in ("r", "c"):
        with shelve.open(path, flag) as things:
            print({key: things[key] for key in things})
