"""`callable(x)` tells functions and objects with `__call__` from other values."""

from typing import Callable


class Doubler:
    def __call__(self, x: int) -> int:
        return x * 2


class Plain:
    pass


def hi() -> None:
    print("hi")


def negative(x: int) -> int:
    return -x


def run(action: Callable[[], None] | int | None) -> None:
    if callable(action):
        action()
    elif action is None:
        print("nothing")
    else:
        print(action + 1)


run(1)
run(hi)
run(None)
run(lambda: print("a"))


def value(x: int | Callable[[], int]) -> int:
    return x() if callable(x) else x


print(value(3), value(lambda: 4))
xs: list[Callable[[], None] | int] = [1, lambda: print("x"), hi, 5]
for x in xs:
    if not isinstance(x, int):
        x()
    else:
        print(x)
print(callable(hi), callable(3), callable(Doubler()), callable(Plain()), callable(Doubler), callable("a"))
table: dict[str, int | Callable[[int], int]] = {"a": 1, "b": Doubler(), "c": negative, "d": lambda x: x * x}
for name, entry in table.items():
    print(name, entry(-3) if callable(entry) else entry)


def get(default: str | Callable[[], str] = "x") -> str:
    if callable(default):
        return default()
    return default


print(get(), get("y"), get(lambda: "z"))
for each in [Doubler(), None]:
    print(callable(each))
