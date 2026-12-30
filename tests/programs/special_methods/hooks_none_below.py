"""`count` and `index` ask the `__eq__` that a class has from the one above it about `None`."""


class T0:
    def __init__(self, a0: float) -> None:
        self.a = a0

    def __eq__(self, other: object) -> bool:
        print("eq T0", other is None)
        return isinstance(other, T0) and self.a == other.a


class T0S1(T0):
    pass


o: list[T0 | None] = [T0S1(1.0)]
print(o.count(None))
print(o.index(o[0]))
print(o == [None], [None] == o)
