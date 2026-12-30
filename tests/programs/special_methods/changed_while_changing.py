"""`place op= value`, where the value gives the place another object. Python keeps the old one."""


def one(d: dict[str, int], xs: list[int], s: set[int], t: tuple[int, ...], text: str, n: int) -> None:
    e, ys, u = d, xs, s
    d |= (d := {"new": 1})
    xs += (xs := [7])
    s |= (s := {9})
    t += (t := (5, 6))
    text += (text := "new")
    n += (n := 100)
    print(d, xs, sorted(s), t, text, n, e, ys, sorted(u))


def two(xs: list[int], s: set[int]) -> None:
    ys = xs
    xs += [0] if (xs := [8]) else []
    print(xs, ys)
    s &= (s := {1})
    s -= (s := {2})
    s ^= (s := {3})
    print(sorted(s))
    i = 0
    zs = [1, 2, 3]
    zs[i] += (i := 2)
    zs[i] += len(zs := [5])
    print(zs, i)


class Bag:
    shared = [0]

    def __init__(self) -> None:
        self.xs = [1]
        self.d = {"a": 1}
        self.rows = [[1], [2]]
        self.by_name = {"a": [1], "b": [2]}

    def new_list(self) -> list[int]:
        self.xs = [10]
        return [2]

    def new_dict(self) -> dict[str, int]:
        self.d = {}
        return {"b": 2}

    def new_row(self) -> list[int]:
        self.rows[0] = []
        self.by_name["a"] = []
        return [3]

    def fewer_rows(self) -> list[int]:
        self.rows.pop()
        self.by_name.pop("b")
        return [4]

    def new_shared(self) -> list[int]:
        Bag.shared = []
        return [5]


total = [1]
counts = {"a": 1}


def new_total() -> list[int]:
    global total, counts
    total, counts = [], {}
    return [2]


def inner() -> list[int]:
    kept = [1]

    def change() -> list[int]:
        nonlocal kept
        kept = []
        return [2]

    first = kept
    kept += change()
    kept += [3] if len(change()) > 5 else [4]
    return kept + first


one({"a": 1}, [1], {1}, (1,), "a", 1)
two([1], {1, 2, 3})
b = Bag()
b.xs += b.new_list()
b.d |= b.new_dict()
b.rows[0] += b.new_row()
b.by_name["a"] += b.new_row()
Bag.shared += b.new_shared()
print(b.xs, b.d, b.rows, b.by_name, Bag.shared)
b.by_name["b"] += b.fewer_rows()
print(b.by_name, b.rows)
b.by_name["b"] = [7]
try:
    b.rows[1] += [1]
except IndexError as error:
    print(error)
b.rows.append([6])
try:
    b.rows[1] += b.fewer_rows()
except IndexError as error:
    print(error, b.rows)
before = total
total += new_total()
print(total, before, counts)
total += new_total() if total else []
print(total, before)
xs = [1]
ys = xs
xs += (xs := [2])
print(xs, ys, inner())
c = d = Bag()
c.xs += [5] if (c := Bag()) else []
print(c.xs, d.xs)
