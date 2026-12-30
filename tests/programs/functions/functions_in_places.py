"""Functions with defaults as results, attributes and items of lists inside of each other."""

from collections.abc import Callable


def plain(x: int) -> int:
    return x + 1


def more(x: int, by: int = 10) -> int:
    return x * by


def run(all: list[Callable[[int], int]], x: int) -> list[int]:
    return [f(x) for f in all]


print(run([plain, more], 2))


def all_of() -> list[Callable[[int], int]]:
    return [plain, more]


class Holder:
    def __init__(self) -> None:
        self.all: dict[str, list[Callable[[int], int]]] = {"a": [plain, more], "b": [more, plain, abs]}
        self.last: Callable[[int], int] = plain if len(self.all) > 3 else more


h = Holder()
print([f(3) for f in all_of()], [f(3) for f in h.all["a"]], [f(3) for f in h.all["b"]], h.last(3))
nested: list[list[Callable[[int], int]]] = [[plain], [more], [plain, more]]
print([[f(5) for f in fs] for fs in nested])
pairs: list[tuple[str, Callable[[int], int]]] = [("p", plain), ("m", more)]
print([(name, f(6)) for name, f in pairs])
nested.append([more, plain])
pairs += [("m", more), ("m", more)]
print(nested[-1][0](1), pairs[-1][1](-7), pairs[-2][1](-7))
