"""What is known about an attribute ends with a call, a property or `__exit__` that changes it."""

from collections.abc import Callable


class M:
    def __init__(self) -> None:
        self.state: int | str = 0

    def flip(self) -> int:
        self.state = "s"
        return 1

    @property
    def size(self) -> int:
        return self.flip()

    def __len__(self) -> int:
        return self.flip()

    def __enter__(self) -> int:
        return 1

    def __exit__(self, a: object, b: object, c: object) -> None:
        self.flip()


m = M()
later: Callable[[], int] = m.flip


def work(m: M, xs: list[int]) -> None:
    if isinstance(m.state, int):
        print(m.size)
        print(m.state + 1)
    if isinstance(m.state, int):
        print(len(m))
        print(m.state + 1)
    if isinstance(m.state, int):
        later()
        print(m.state + 1)
    if isinstance(m.state, int) and m.flip():
        print(m.state + 1)
    if isinstance(m.state, int):
        print(xs and m.flip())
        print(m.state + 1)
    if isinstance(m.state, int):
        print([m.flip() for x in xs])
        print(m.state + 1)
    if isinstance(m.state, int):
        print([(m.state + 1, m.flip()) for x in xs])
    if isinstance(m.state, int):
        for x in xs:
            print(m.state + 1)
            print(m.size)
    if isinstance(m.state, int):
        try:
            print(m.flip())
        except ValueError:
            print(m.state + 1)
    with m:
        assert isinstance(m.state, int)
    print(m.state + 1)


work(m, [1, 2])


def names(xs: list[int]) -> None:
    value: int | str = 1
    if xs and (value := "a"):
        print(value)
    print(value + 1)


wrong: list[tuple[str, int] | tuple[int, int, int]] = [("a", 1), (1, 2, 3)]
for a, b in wrong:
    print(a, b)


class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value


box = Box(None)
texts: Box[int | str] = Box(1.5)
