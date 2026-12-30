"""`**` with something that can't be the arguments of the function."""

from typing import Any


class Own:
    def write(self, text: str) -> int:
        return len(text)


def f(a: int, b: int = 2) -> int:
    return a + b


def g(a: int, *args: int, **others: int) -> None:
    print(a, args, others)


numbers: dict[int, int] = {1: 2}
texts: dict[str, str] = {"a": "b"}
some: dict[str, int] | None = {"a": 1}
print(f(**numbers))
print(f(**texts))
print(f(**some))
print(f(**5))
print(f(1, **{"c": 1}))
print(f(1, a=1))
print(f(1, 2, 3))
print(f(*texts))
g(1, *["a"], **{"b": "c"})
print(sorted([1], reverse=True, reverse=False))
print(int("5", base=8, base=2))
print("a", sep="", sep=" ")
print(*["a"], file=Own())
print(sum((x for x in [1]), start=f(1)))
print(sum(["a"]))
print(type(f))
print(max(1, 2, key=f))
print(max(1))
print(max())
print(min(1, "a"))
