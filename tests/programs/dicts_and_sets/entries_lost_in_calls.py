"""A function removes or replaces an entry that its caller still reads.

Every way has a class of its own, because what one of them lets go says nothing about the others. They have no base in
common, which would make them one kind. Functions with a `try` stay functions, so their callers only know what they can do.
The dictionary or set is needed until the end, because nothing in it lives longer than that.
Three new objects then use the memory of those that are gone, and stay until the old one was read.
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
        count = pop(popped, one)
        b = [Popped(made("b")) for _ in range(3)]
        print(count, one.name, one.uses, len(popped), b[0].name)
        break
    taken = {Taken(made("c")): 1}
    for two in taken:
        two.uses += 1
        count = take(taken)
        d = [Taken(made("d")) for _ in range(3)]
        print(count, two.name, two.uses, len(taken), d[0].name)
        break
    cleared = {Cleared(made("e")): Cleared(made("f"))}
    for key, value in cleared.items():
        key.uses += 1
        count = clear(cleared)
        g = [Cleared(made("g")) for _ in range(3)]
        print(count, key.name, key.uses, value.name, len(cleared), g[0].name)
        break
    deleted = {Deleted(made("h")): 1}
    for three in deleted:
        three.uses += 1
        count = delete(deleted, three)
        i = [Deleted(made("i")) for _ in range(3)]
        print(count, three.name, three.uses, len(deleted), i[0].name)
        break


def values() -> None:
    updated = {"a": Updated(made("j"))}
    one = updated["a"]
    one.uses += 1
    count = update(updated)
    k = [Updated(made("k")) for _ in range(3)]
    print(count, one.name, one.uses, updated["a"].name, k[0].name)
    merged = {"a": Merged(made("l"))}
    two = merged["a"]
    two.uses += 1
    count = merge(merged)
    m = [Merged(made("m")) for _ in range(3)]
    print(count, two.name, two.uses, merged["a"].name, m[0].name)
    replaced = {"a": Replaced(made("n"))}
    three = replaced["a"]
    three.uses += 1
    count = replace(replaced)
    o = [Replaced(made("o")) for _ in range(3)]
    print(count, three.name, three.uses, replaced["a"].name, o[0].name)


def members() -> None:
    shared = {Common(made("p"))}
    for one in shared:
        one.uses += 1
        count = common(shared)
        q = [Common(made("q")) for _ in range(3)]
        print(count, one.name, one.uses, len(shared), q[0].name)
        break
    lessened = {Less(made("r"))}
    for two in lessened:
        two.uses += 1
        count = less(lessened, lessened.copy())
        s = [Less(made("s")) for _ in range(3)]
        print(count, two.name, two.uses, len(lessened), s[0].name)
        break
    changed = {Either(made("t"))}
    for three in changed:
        three.uses += 1
        count = either(changed, changed | {Either(made("u"))})
        v = [Either(made("v")) for _ in range(3)]
        print(count, three.name, three.uses, len(changed), v[0].name)
        break
    removed = {Removed(made("w"))}
    for four in removed:
        four.uses += 1
        count = remove(removed)
        x = [Removed(made("x")) for _ in range(3)]
        print(count, four.name, four.uses, len(removed), x[0].name)
        break
    kept = {Kept(made("y"))}
    for five in kept:
        five.uses += 1
        count = add(kept)
        z = [Kept(made("z")) for _ in range(3)]
        print(count, five.name, five.uses, len(kept), z[0].name)
        break


for _ in range(2):
    keys()
    values()
    members()
