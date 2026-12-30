"""Unions of more than eight types in lists and as keys, and patterns for sequences and dictionaries in unions."""


class D:
    pass


class Of:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Of) and self.n == other.n


T = int | str | float | bool | list[int] | D | tuple[int, str] | dict[str, int] | set[int]
d = D()
xs: list[T] = [1, "a", 2.5, True, [1, 2], d, (1, "x"), {"a": 1}, {3}]


def one(x: T) -> T:
    return x


print(
    1 in xs, "a" in xs, 2.5 in xs, 0 in xs, [1, 2] in xs, [1] in xs, d in xs, D() in xs, (1, "x") in xs, {"a": 1} in xs
)
print({"a": 2} in xs, {3} in xs, "b" not in xs, one(1) in xs, one("q") in xs, one([1, 2]) in xs)
print(xs.index("a"), xs.index([1, 2]), xs.count(1), xs.count(True), xs.count(one(1)), xs.count("z"))
xs.remove("a")
xs.remove(one([1, 2]))
print(len(xs), xs[0] == 1, xs[0] == one(1), one(3) == 3.0, one("a") == "a", one("a") == one("a"), one({3}) == {3})
v = one("text")
if isinstance(v, str):
    print(v.upper())
ys: list[T | None] = [None, 1]
print(None in ys, 1 in ys, 2 in ys, ys.index(None), ys.count(None), xs == xs, ys == [None, 1])


def kind(v: str | tuple[int, int] | dict[str, int]) -> str:
    match v:
        case (1, 2):
            return "one two"
        case {"a": 2}:
            return "a is two"
        case {"a": n, "b": 1}:
            return f"b is one, a is {n}"
        case _:
            return "other"


def pair(v: str | tuple[int, str]) -> str:
    match v:
        case (1 | 2 | 3, ""):
            return "small and empty"
        case (n, "x"):
            return f"x and {n}"
        case "x":
            return "only x"
        case _:
            return "other"


for w in [{"a": 2}, {"a": 3, "b": 1}, {"c": 1}, "t"]:
    print(kind(w))
for p in [(1, ""), (4, ""), (5, "x"), "x", "y"]:
    print(pair(p))


def key(k: int | str | float | bool | tuple[int, str] | tuple[int, int] | tuple[str, str] | tuple[int, int, int] | tuple[str, int]) -> (
    int | str | float | bool | tuple[int, str] | tuple[int, int] | tuple[str, str] | tuple[int, int, int] | tuple[str, int]
):
    return k


names = {key(1): "one", key("a"): "text", key((1, 2)): "pair", key((1, 2, 3)): "three"}
names[key(2.5)] = "float"
names[1.0] = "same"
print(
    names, 1 in names, True in names, (1, 2) in names, names.get("a"), names[(1, 2, 3)], ("a", 1) in names, "b" in names
)
del names["a"]
print(names.pop((1, 2)), len(names), names.get(key("a"), "gone"), len({key(1), key(1.0), key(True), key("x")}))
