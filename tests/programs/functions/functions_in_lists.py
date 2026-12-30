"""Functions that take more than a `Callable` says, next to objects and lambdas in lists."""

from collections.abc import Callable


def plain(x: int) -> int:
    return x + 1


def more(x: int, by: int = 10) -> int:
    return x * by


def rest(*xs: int) -> int:
    return len(xs)


class Counter:
    def __init__(self) -> None:
        self.count = 0

    def __call__(self, x: int) -> int:
        self.count += x
        return self.count


a: list[Callable[[int], int]] = [plain, more]
b: list[Callable[[int], int]] = [abs, plain, more, rest]
c: list[Callable[[int], int]] = [more, lambda x: x - 1, abs, Counter()]
d: dict[str, Callable[[int], int]] = {"a": Counter(), "b": lambda x: x, "c": abs}
e: tuple[Callable[[int], int], ...] = (more, plain, Counter())
for f in a + b + c + list(d.values()) + list(e):
    print(f(3), end=" ")
print()


def run(all: list[Callable[[int], int]], x: int) -> list[int]:
    return [f(x) for f in all]


print(run([plain, more], 2), run([Counter(), lambda x: 5], 2), run([abs, plain], -2))
g: Callable[[int], int] = plain if len(a) > 5 else more
print(g(4))
