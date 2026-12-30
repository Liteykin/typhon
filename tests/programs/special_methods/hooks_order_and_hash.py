"""The order and the hash that `@dataclass` writes, next to `__gt__` and `__hash__` written by hand."""

from dataclasses import dataclass


@dataclass(order=True)
class Version:
    major: int
    minor: int
    tag: str = ""


@dataclass(frozen=True)
class Key:
    name: str
    n: int


@dataclass(frozen=True, order=True)
class Cell:
    row: int
    col: int
    weight: float = 0.5


@dataclass(order=True)
class Big:
    a: int
    b: int
    c: int
    d: int
    e: int
    f: tuple[int, str]


class Id:
    def __init__(self, n: int) -> None:
        self.n = n

    def __hash__(self) -> int:
        return self.n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Id) and other.n == self.n

    def __repr__(self) -> str:
        return f"Id({self.n})"


class Huge:
    def __init__(self, n: int) -> None:
        self.n = n

    def __hash__(self) -> int:
        return self.n * 10**20 - 1

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Huge) and other.n == self.n


class OnlyGreater:
    def __init__(self, n: int) -> None:
        self.n = n

    def __gt__(self, other: "OnlyGreater") -> bool:
        return self.n > other.n

    def __repr__(self) -> str:
        return f"G{self.n}"


versions = [Version(1, 2), Version(1, 0, "b"), Version(0, 9), Version(1, 0, "a")]
print(sorted(versions), min(versions), max(versions))
print(
    Version(1, 2) < Version(1, 3),
    Version(1, 2) >= Version(1, 2),
    Version(1, 2) > Version(1, 2, "x"),
    Version(2, 0) <= Version(1, 9),
)
print(sorted(versions, reverse=True)[0], max(versions, key=lambda v: (v.minor, v)))
bigs = [Big(1, 2, 3, 4, 5, (i % 3, str(i))) for i in range(7)]
bigs.sort()
print([b.f for b in bigs], bigs[0] < bigs[1], bigs[3] >= bigs[5])
keys: dict[Key, int] = {}
for i in range(20):
    k = Key("k" + str(i % 3), i % 2)
    keys[k] = keys.get(k, 0) + 1
print(keys, Key("k1", 1) in keys, Key("k1", 2) in keys)
cells = {Cell(i % 5, i % 3) for i in range(40)}
print(len(cells), sorted(cells)[:4], hash(Cell(1, 2)) == hash((1, 2, 0.5)))
print({Id(5), Id(1), Id(9), Id(1), Id(17), Id(33)})
ids = {Id(i * 7 % 40) for i in range(30)}
print(ids, Id(7) in ids, ids - {Id(0), Id(7)}, len(ids | {Id(100)}))
ids.discard(Id(14))
print(ids)
print(
    hash(1),
    hash(-1),
    hash(2**61 - 1),
    hash(2**61),
    hash(10**30),
    hash(-10**30),
    hash(True),
    hash(1.0),
    hash(0.5),
    hash(None),
)
print(hash((1, 2)), hash((1, (2, 3.5), None)), hash((-1,)), hash(Id(-1)), hash(Id(12345)))
print(hash(Huge(1)), hash(Huge(5)), hash(Huge(0)), len({Huge(1), Huge(1), Huge(2)}))
print(hash("a") == hash("a"), hash(("a", 1)) == hash(("a", 1)))
gs = [OnlyGreater(3), OnlyGreater(1), OnlyGreater(2)]
print(sorted(gs), max(gs), min(gs), sorted(gs, reverse=True))
big = 10**25
print(hash(big), hash((big, 1)), hash(big + 1) == hash(big) + 1)


def digest(n: int) -> int:
    return hash(n * n)


print(digest(3), digest(10**12), digest(-1))
nested: dict[tuple[int, Id], list[Id]] = {(1, Id(2)): [Id(3)]}
nested[(1, Id(2))].append(Id(4))
nested[(1, Id(3))] = []
print(nested, nested == {(1, Id(2)): [Id(3), Id(4)], (1, Id(3)): []}, list(nested.items()))
