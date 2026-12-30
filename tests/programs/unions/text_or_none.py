"""Lists of texts that can be `None`: `in`, `index`, `count`, `==` and `sorted`."""


def pick(n: int) -> str | None:
    return None if n < 1 else "a" * n


xs: list[str | None] = [pick(0), pick(1), "b", None]
print(xs, xs.index(None), None in xs, "b" in xs, "c" in xs, xs == [None, "a", "b", None], xs.count(None))
for x in xs:
    print(x == "a", "a" == x, x == pick(1), x == pick(0), x in ["a", None], x in ["a"])
pairs = [(1, pick(0)), (0, "x"), (1, "y")]
print(pairs, pairs[0] == (1, None), (1, None) in pairs, pairs[1:])
print(sorted([x for x in xs if x is not None]), [x or "-" for x in xs])
