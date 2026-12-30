"""A function removes or replaces an entry that its caller still reads.

Every way has a class of its own, because what one of them lets go says nothing about the others. They have no base in
common, which would make them one kind. Functions with a `try` stay functions, so their callers only know what they can do.
The dictionary or set is needed until the end, because nothing in it lives longer than that.
"""

import sys
from dataclasses import dataclass

ONE = len(sys.argv)


def made(name: str) -> str:
    """A text that isn't a part of the program."""
    return name * ONE + str(ONE)


@dataclass(eq=False)
class Popped:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Taken:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Cleared:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Deleted:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Updated:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Merged:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Replaced:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Common:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Less:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Either:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Removed:
    name: str
    uses: int = 0


@dataclass(eq=False)
class Kept:
    name: str
    uses: int = 0


def pop(all: dict[Popped, int], key: Popped) -> int:
    try:
        all.pop(key)
        return len(all)
    except KeyError:
        return -1


def take(all: dict[Taken, int]) -> int:
    try:
        all.popitem()
        return len(all)
    except KeyError:
        return -1


def clear(all: dict[Cleared, Cleared]) -> int:
    try:
        all.clear()
        return len(all)
    except KeyError:
        return -1


def delete(all: dict[Deleted, int], key: Deleted) -> int:
    try:
        del all[key]
        return len(all)
    except KeyError:
        return -1


def update(all: dict[str, Updated]) -> int:
    try:
        all.update({"a": Updated(made("new"))})
        return len(all)
    except KeyError:
        return -1


def merge(all: dict[str, Merged]) -> int:
    try:
        all |= {"a": Merged(made("new"))}
        return len(all)
    except KeyError:
        return -1


def replace(all: dict[str, Replaced]) -> int:
    try:
        all["a"] = Replaced(made("new"))
        return len(all)
    except KeyError:
        return -1


def common(all: set[Common]) -> int:
    try:
        all &= {Common(made("other"))}
        return len(all)
    except KeyError:
        return -1


def less(all: set[Less], other: set[Less]) -> int:
    try:
        all -= other
        return len(all)
    except KeyError:
        return -1


def either(all: set[Either], other: set[Either]) -> int:
    try:
        all ^= other
        return len(all)
    except KeyError:
        return -1


def remove(all: set[Removed]) -> int:
    try:
        all.intersection_update({Removed(made("other"))})
        return len(all)
    except KeyError:
        return -1


def add(all: set[Kept]) -> int:
    try:
        all.add(Kept(made("new")))
        all.update({Kept(made("newer"))})
        all |= {Kept(made("newest"))}
        return len(all)
    except KeyError:
        return -1


def keys() -> None:
    popped = {Popped(made("a")): 1}
    for one in popped:
        one.uses += 1
        print(pop(popped, one), Popped(made("b")).name, one.name, one.uses, len(popped))
        break
    taken = {Taken(made("c")): 1}
    for two in taken:
        two.uses += 1
        print(take(taken), Taken(made("d")).name, two.name, two.uses, len(taken))
        break
    cleared = {Cleared(made("e")): Cleared(made("f"))}
    for key, value in cleared.items():
        key.uses += 1
        print(clear(cleared), Cleared(made("g")).name, key.name, key.uses, value.name, len(cleared))
        break
    deleted = {Deleted(made("h")): 1}
    for three in deleted:
        three.uses += 1
        print(delete(deleted, three), Deleted(made("i")).name, three.name, three.uses, len(deleted))
        break


def values() -> None:
    updated = {"a": Updated(made("j"))}
    one = updated["a"]
    one.uses += 1
    print(update(updated), Updated(made("k")).name, one.name, one.uses, updated["a"].name)
    merged = {"a": Merged(made("l"))}
    two = merged["a"]
    two.uses += 1
    print(merge(merged), Merged(made("m")).name, two.name, two.uses, merged["a"].name)
    replaced = {"a": Replaced(made("n"))}
    three = replaced["a"]
    three.uses += 1
    print(replace(replaced), Replaced(made("o")).name, three.name, three.uses, replaced["a"].name)


def members() -> None:
    shared = {Common(made("p"))}
    for one in shared:
        one.uses += 1
        print(common(shared), Common(made("q")).name, one.name, one.uses, len(shared))
        break
    lessened = {Less(made("r"))}
    for two in lessened:
        two.uses += 1
        print(less(lessened, lessened.copy()), Less(made("s")).name, two.name, two.uses, len(lessened))
        break
    changed = {Either(made("t"))}
    for three in changed:
        three.uses += 1
        print(either(changed, changed | {Either(made("u"))}), Either(made("v")).name, three.name, three.uses, len(changed))
        break
    removed = {Removed(made("w"))}
    for four in removed:
        four.uses += 1
        print(remove(removed), Removed(made("x")).name, four.name, four.uses, len(removed))
        break
    kept = {Kept(made("y"))}
    for five in kept:
        five.uses += 1
        print(add(kept), Kept(made("z")).name, five.name, five.uses, len(kept))
        break


for _ in range(2):
    keys()
    values()
    members()
