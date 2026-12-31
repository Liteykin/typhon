"""Databases, shelves and files keep what was written, even if nobody closes them."""
import dbm.dumb
import shelve
import tempfile
from pathlib import Path


def fill(folder: Path) -> None:
    database = dbm.dumb.open(str(folder / "plain"), "n")
    database["name"] = "value"
    database["other"] = b"\x00\xff"


def keep(folder: Path) -> None:
    with dbm.dumb.open(str(folder / "shelf"), "n"):
        pass
    shelf: shelve.Shelf[list[int]] = shelve.Shelf(dbm.dumb.open(str(folder / "shelf"), "c"), writeback=True)
    shelf["numbers"] = [1, 2]
    shelf["numbers"].append(3)


with tempfile.TemporaryDirectory() as name:
    folder = Path(name)
    fill(folder)
    with dbm.dumb.open(str(folder / "plain"), "r") as database:
        print(sorted(database.keys()), database[b"name"], database["other"])
    keep(folder)
    found: shelve.Shelf[list[int]] = shelve.Shelf(dbm.dumb.open(str(folder / "shelf"), "r"))
    print(list(found), found["numbers"])
    found.close()
