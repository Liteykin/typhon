"""Loops, `zip`, `enumerate` and `in` for a tuple whose items have several types."""

t = (1, "a", 2.5)
for x in t:
    if isinstance(x, str):
        print("text", x)
    else:
        print(x + 1)
for y in ("k", None, 3):
    print(y is None, y)


def g(p: tuple[str, int]) -> list[str]:
    return [f"{x!r}" for x in p]


print(g(("a", 1)), list(t), list(("a", None)), set(("a", 1, "a")) == {1, "a"})
for i, z in enumerate(t):
    print(i, z)
for a, b in zip(t, (True, "b", None)):
    print(a, b)
print([str(x) for x in reversed(t)], " ".join(str(x) for x in t), max(len(str(x)) for x in t))
u: list[int | str] = [*("a", 1), 3]
u.extend((1, "b"))
print(u, any(x == "a" for x in t), "a" in t, all(t), any(t))


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"A({self.n})"


class B:
    def __repr__(self) -> str:
        return "B()"


for o in (A(1), B(), "s"):
    print(o, type(o).__name__)
for q in (1, 2.5, True):
    print(q)
for r in ((1, "a"), (2, None)):
    print(r)
for s in ([1], (2, 3), {4: 5}):
    print(s)
