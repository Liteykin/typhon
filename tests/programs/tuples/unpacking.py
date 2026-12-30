"""`a, *b, c = x` in assignments and loops."""

first, *rest = [1, 2, 3]
print(first, rest)
*init, last = [1, 2, 3]
print(init, last)
a, *mid, z = "a b c d".split()
print(a, mid, z)
a, *mid, z = "a d".split()
print(a, mid, z)
x, *ys = 1, 2, 3
print(x, ys)
p, *q = (1, 2.5, 3.5)
print(p, q)
for name, *scores in [["a", "1", "2"], ["b"], ["c", "7"]]:
    print(name, scores, sum(int(s) for s in scores))
rows = [[1, 2, 3], [4, 5]]
print([sum(more) - head for head, *more in rows])
for i, (h, *t) in enumerate(rows):
    print(i, h, t)
top, *more_rows = rows
more_rows.append([9])
print(top, more_rows, rows)
objs = [["x"], ["y"], ["z"]]
o, *others = objs
others[0].append("!")
print(objs, o, others)


def head_tail(xs: list[int]) -> tuple[int, list[int]]:
    head, *tail = xs
    return head, tail


print(head_tail([5]), head_tail([5, 6]))


def split(line: str) -> str:
    try:
        cmd, *args = line.split()
        return f"{cmd}({', '.join(args)})"
    except ValueError as e:
        return str(e)


print(split("add 1 2"), split(""), split("x"))


def at_ends(xs: list[int]) -> str:
    try:
        *a, b, c = xs
        return f"{a} {b} {c}"
    except ValueError as e:
        return str(e)


print(at_ends([1, 2, 3, 4]), at_ends([1, 2]), at_ends([1]))


class P:
    def __init__(self) -> None:
        self.v = 0


o2 = P()
o2.v, *k = [4, 5, 6]
print(o2.v, k)


def f(xs: list[str] | None = None) -> int:
    best = 0
    for x in xs or []:
        best = max(best, len(x))
    return best


print(f(), f(["a","abc"]))


def g(d: dict[str, int] | None, s: set[int] | None = None) -> int:
    d = d or {}
    s = s or {1, 2}
    t = d or {"x": 4}
    return sum(d.values()) + sum(s) + len(t)


print(g({"a": 3}), g(None, {5}), g({}))


def lists(xs: list[list[int]] | None) -> list[list[int]]:
    return xs or [[]]


print(lists(None), lists([]), lists([[1]]))
