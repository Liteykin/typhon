"""`*args`, `*` and `/` in functions and methods, and `f(*items)` for `print` and others."""

from dataclasses import dataclass


def total(*numbers: int) -> int:
    result = 0
    for n in numbers:
        result += n
    return result + len(numbers)


def tagged(tag: str, *parts: str, sep: str = " ", end: str = "") -> str:
    return f"<{tag}>" + sep.join(parts) + end


def only_named(a: int, *, b: int, c: float = 0.5) -> str:
    return f"{a} {b} {c}"


def only_place(a: int, b: int = 2, /, c: int = 3) -> int:
    return a * 100 + b * 10 + c


def passes_on(*xs: int, twice: bool = False) -> int:
    return total(*xs) + (total(*xs, *xs) if twice else 0)


class Log:
    def __init__(self, name: str, *tags: str, level: int = 0) -> None:
        self.name = name
        self.tags = list(tags)
        self.level = level

    def add(self, *tags: str) -> "Log":
        self.tags.extend(tags)
        self.tags += tags[1:]
        return self

    @staticmethod
    def join(*tags: str) -> str:
        return "/".join(tags)


@dataclass
class Point:
    x: int
    y: int

    def __str__(self) -> str:
        return f"({self.x}; {self.y})"


def pair(a: int, b: str) -> str:
    return b * a


print(total(), total(1), total(1, 2, 3), total(*[4, 5]), total(1, *(2, 3), *range(3), 9))
print(tagged("a"), tagged("b", "x"), tagged("c", "x", "y", sep="-"), tagged("d", *["p", "q"], end="!"))
print(only_named(1, b=2), only_named(1, c=1.5, b=3), only_named(b=4, a=5))
print(only_place(1), only_place(1, 5), only_place(1, 5, 7), only_place(4, c=9))
print(passes_on(1, 2), passes_on(1, 2, twice=True), passes_on(*{7}), passes_on(twice=True))
log = Log("n", "a", "b", level=3)
print(log.name, log.tags, log.level, log.add("c", "d").tags, Log("m").tags, Log.join("u", *log.tags))
both = (3, "ab")
print(pair(*both), pair(*(2, "xy")))
xs = [3, 1, 2]
print(*xs)
print(*xs, sep=", ")
print("a", *xs, "b", sep="|", end=".\n")
print(*xs, *"hey", *[1.5, 2.5], sep="")
print(*xs, "end")
print(*xs, *"hey", "end", *xs)
print("start", *[])
print(*[])
print(*[], "x", *[], sep="-")
print(*(Point(i, i * i) for i in range(4)), sep=" -> ")
print(*{"k": 1, "l": 2})
ys = [*xs, 10, *range(2), *xs[:1]]
print(ys, [*xs], [*"abc"], [*(1, 2), *{5}])
print({*xs, 7}, {*xs, *ys}, {*"a"})
first = {"a": 1, "b": 2}
print({**first}, {**first, "b": 3, "c": 4}, {"z": 0, **first}, {**first, **{"q": 9}}, {**{}, "a": 1})
copy = [*xs]
copy.append(5)
print(xs, copy)
names: list[str | None] = [*["a", "b"], None]
print(names)
print(*names, sep=" / ")


def changed(*args: int) -> list[int]:
    xs.append(100)
    return list(args)


print(changed(*xs), xs)
print(sum([*xs, *xs]), max([*xs]))
points = [Point(1, 2), Point(3, 4)]
print(*points, *[*points, Point(5, 6)])
