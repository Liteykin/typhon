"""Tuples that contain their own type: as chains, trees and keys."""

import json

type Pairs = None | tuple[int, Pairs]
type Expr = int | tuple[Expr, Expr]
type Deep = str | tuple[Deep, ...] | dict[str, Deep] | set[str] | tuple[int, Deep, list[Deep]]
type Key = str | tuple[str, Key, Key]
type Row = float | list[Row | None]


def length(pairs: Pairs) -> int:
    count = 0
    while pairs is not None:
        count += 1
        pairs = pairs[1]
    return count


pairs: Pairs = None
for i in range(5):
    pairs = (i, pairs)
print(pairs, length(pairs), hash(pairs) == hash((4, (3, (2, (1, (0, None)))))), pairs == (4, None))
e: list[Expr] = [(1, 2), 3, ((1, 2), 3)]
print(e, (1, 2) in e, e.count(3), sorted(map(str, e)), {(1, 2): "x"}[(1, 2)], f"{e[2]!r:>20}")
seen: set[Expr] = set(e) | {(1, 2), 7}
print(len(seen), ((1, 2), 3) in seen, 8 in seen, seen == {7, 3, (1, 2), ((1, 2), 3)})
deep: Deep = ("a", {"b": (1, "c", ["d", ("e",)])}, {"f"})
print(deep, len(deep), deep == ("a", {"b": (1, "c", ["d", ("e",)])}, {"f"}))
keys: dict[Key, int] = {"a": 1, ("+", "a", ("-", "b", "c")): 2}
keys[("+", "a", ("-", "b", "c"))] += 5
keys[("x", "y", "z")] = 1
print(keys, max(keys.values()), ("x", "y", "z") in keys)
rows: Row = json.loads("[1.5, [2.5, null, [3.5]], 4.5]")
print(rows, json.dumps(rows))


def flat(row: Row | None) -> list[float]:
    if row is None:
        return []
    if isinstance(row, float):
        return [row]
    return [x for part in row for x in flat(part)]


print(flat(rows), sum(flat(rows)))


def build(depth: int) -> Expr:
    return depth if depth == 0 else (build(depth - 1), depth)


def show(e: Expr) -> str:
    if isinstance(e, int):
        return str(e)
    left, right = e
    return f"({show(left)} {show(right)})"


print(show(build(6)), build(3))
swapped = [(b, a) for a, b in [x for x in e if not isinstance(x, int)]]
print(swapped)
a, b = build(2), build(2)
print(a == b, a != b, a in [b], [a, b].index(b), a is None)
x: Expr = 1
for i in range(3):
    x = (x, x)
print(x, str(x).count("1"))
