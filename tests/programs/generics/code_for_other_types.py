"""Tests of types in generic functions, where one branch makes no sense for some of the types."""

from typing import Callable


def pick[T: (int, str)](x: T, y: T | None = None) -> str:
    total = x if y is None else y
    if y is not None:
        print("has one", y)
    else:
        print("none")
    word = x * 2 if isinstance(x, int) else x.upper()
    if isinstance(x, int) and x > 3:
        print("large", x - 1)
    if not isinstance(x, int) or x > 3:
        print("text or large")
    return f"{total} {word}"


def later[T: (int, str, list[int])](x: T) -> int:
    match x:
        case int():
            return x + 1
        case str():
            names = sorted(x, key=lambda c: c.upper())
            return len("".join(names))
        case _:
            def add(a: int) -> int:
                return a + x[0]

            return sum(add(y) for y in x)


def early[T: (int, str)](x: T) -> T:
    if isinstance(x, int):
        values = [x, x + 1]
        print(values[-1])
        return x
    assert isinstance(x, str)
    made: Callable[[str], str] = lambda t: t + x
    print(made("a"))
    for c in x:
        if c == "b":
            break
    else:
        print("no b")
    return x


class Box[T: (int, str)]:
    def __init__(self, value: T) -> None:
        self.value = value

    def show(self) -> str:
        if isinstance(self.value, int):
            return str(self.value + 1)
        return self.value.upper()

    def both[U: (int, str)](self, other: U) -> str:
        if isinstance(self.value, int):
            if isinstance(other, int):
                return str(self.value + other)
            return other * self.value
        elif isinstance(other, int):
            return self.value * other
        return self.value + other


print(pick(5), pick("a"), pick(1, 2), pick("a", "c"))
print(later(1), later("cba"), later([4, 5]))
print(early(1), early("abc"), early("x"))
print(Box(1).show(), Box("a").show())
for text in (Box(2).both(3), Box(2).both("ab"), Box("cd").both(3), Box("cd").both("ef")):
    print(text)


def show[T: (int, str)](x: T) -> T:
    if isinstance(x, int):
        print(x + 1)
        return x
    print(x.upper())
    return x


def both[T: (int, str, list[int])](x: T) -> str:
    if isinstance(x, int):
        return str(x + 1)
    elif isinstance(x, list):
        return str(len(x) + x[0])
    else:
        return x.upper()


print(show(1), show("a"))
print(both(1), both("a"), both([4, 5]))
