"""Lists of `Any` are sorted, with and without a key, and complain about items that have no order."""

from typing import Any

x: Any = {"a": [1, 3, 2], "b": ["b", "a"]}
x["a"].sort()
print(x)
x["a"].sort(reverse=True)
print(x)
x["a"].sort(key=lambda v: -v)
print(x)
x["b"].sort(key=str, reverse=True)
print(x)
xs: list[Any] = [3, "a", 2.5]
xs.sort(key=str)
print(xs, sorted(xs, key=str), sorted(xs, key=lambda v: str(v)))
ys: list[Any] = [3, 1, 2.5, True]
print(sorted(ys, key=lambda v: -v), sorted(ys, reverse=True), min(ys, key=lambda v: -v), max(ys, key=lambda v: -v))
ys.sort()
print(ys)
ys.sort(key=lambda v: v % 2, reverse=True)
print(ys)
rows: list[dict[str, Any]] = [{"n": 3, "s": "c"}, {"n": 1, "s": "a"}, {"n": 2, "s": "b"}]
print(sorted(rows, key=lambda r: r["n"]))
rows.sort(key=lambda r: r["s"], reverse=True)
print(rows, min(rows, key=lambda r: r["n"]), max(rows, key=lambda r: r["n"])["s"])
print(sorted(rows, key=lambda r: (r["n"] % 2, r["s"])))
print(min(rows, key=lambda r: r["n"], default=None))
things: list[Any] = [{"a": 1}, "abc", 5]
for thing in things:
    try:
        thing.sort()
    except AttributeError as e:
        print(e)
    try:
        thing.sort(key=str)
    except AttributeError as e:
        print(e)
try:
    xs.sort()
except TypeError as e:
    print(e)
try:
    print(sorted(xs, key=lambda v: v))
except TypeError as e:
    print(e)
info: dict[str, Any] = {"b": 1, "a": "x", "c": None}
print(sorted(info.items()), max(info.items()), min(info.items(), key=lambda p: p[0]))
print(sorted(info.items(), key=lambda p: str(p[1])))
pairs: list[tuple[int, Any]] = [(1, "b"), (1, "a"), (0, 5)]
print(sorted(pairs), min(pairs), max(pairs))
pairs.sort(reverse=True)
print(pairs)
pairs.append((0, None))
try:
    pairs.sort()
except TypeError as e:
    print(e)
