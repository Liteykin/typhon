"""When Python asks `__eq__` about `None` in lists, dictionaries and tuples."""


class T0:
    def __init__(self, a: int) -> None:
        self.a = a
        self.more = [a]

    def __eq__(self, other: object) -> bool:
        print("eq", self.a, other is None)
        return True


o: list[T0 | None] = [T0(1), None, T0(2)]
print("count")
print(o.count(None))
print("in")
print(None in o)
print("index")
print(o.index(None))
p: list[T0 | None] = [None]
print("equal")
print(o == p, p == o, p == p, [None] == o)
o.remove(None)
print(len(o))
d: dict[str, T0 | None] = {"a": None}
e: dict[str, T0 | None] = {"a": T0(5)}
print("dicts")
print(d == e, e == d)
t: tuple[int, T0 | None] = (1, None)
u: tuple[int, T0 | None] = (1, T0(6))
print("tuples")
print(t == u, u == t, t == t, u == u)
