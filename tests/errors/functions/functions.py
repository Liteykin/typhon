"""Functions, lambdas and other values that don't fit the `Callable` that is wanted."""

from collections.abc import Callable


def twice(f: Callable[[int], int], x: int) -> int:
    return f(f(x))


def shout(text: str) -> str:
    return text.upper()


def pair(a: int, b: int) -> int:
    return a + b


print(twice(shout, 3))
print(twice(pair, 3))
print(twice(lambda x: str(x), 3))
print(twice(5, 3))
print(twice(shout("a"), 3))
handler = lambda x: x
buttons = [lambda i=i: i for i in range(3)]
print(list(map(pair, [1, 2])))
print(list(filter(shout, [1, 2])))
print(sorted([3, 1], key=pair))


def count() -> Callable[[], int]:
    n = 0

    def step() -> int:
        n += 1
        return n

    return step


values = map(abs, [1, -2])
wrong: Callable[[int], str] = abs
print(twice(f=abs, y=3))
twice.calls = 1
print(shout == shout, {shout: 1})


total = 0


def add(x: int) -> None:
    total += x


from math import sqrt

print(list(map(sqrt, [1, 2])), {a: 1 for a in [shout]})
