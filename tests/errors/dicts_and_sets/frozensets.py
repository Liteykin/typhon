"""Changes of a `frozenset`, and a `set` in its place."""

a = frozenset([1, 2])
a.add(3)
a |= {4}
print(a)
xs: frozenset[list[int]] = frozenset()
print(a | [1], a == [1, 2], a < 3)
b: set[int] = a
c: frozenset[int] = {1, 2}


def f(x: set[int]) -> None: ...


f(a)
print(frozenset(3), a[0], frozenset([1, "a"]))
