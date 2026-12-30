"""`contextmanager` for functions, methods and inner functions, next to each other and nested."""

import contextlib
from collections.abc import Generator, Iterator
from dataclasses import dataclass


@dataclass
class Box:
    items: list[int]
    name: str = "box"


@contextlib.contextmanager
def swallow(log: list[str], what: str) -> Iterator[Box]:
    box = Box([len(log)], what)
    try:
        yield box
    except (KeyError, IndexError) as error:
        log.append(f"swallowed {what} {error!r}")
    except ZeroDivisionError:
        log.append("zero")
        return
    log.append(f"end {what} {box.items}")


@contextlib.contextmanager
def pair(flag: bool) -> Generator[tuple[int, str]]:
    if flag:
        yield 1, "one"
        print("after one")
    else:
        try:
            yield 2, "two"
        finally:
            print("after two")


def pick(xs: list[int], i: int, log: list[str]) -> Box | None:
    found: Box | None = None
    with swallow(log, f"pick {i}") as box:
        box.items.append(xs[i])
        if xs[i] == 0:
            return None
        found = Box([10 // (xs[i] - 1)], "found")
        if xs[i] == 5:
            return found
    if found is None:
        log.append("nothing found")
        return Box([], "none")
    return found


def total(n: int) -> int:
    log: list[str] = []
    result = 0
    for i in range(n):
        with pair(i % 3 == 0) as (a, name), swallow(log, name) as box:
            if i == 7:
                break
            if i % 4 == 1:
                continue
            if i == 6:
                raise KeyError(name)
            box.items.append(i)
            result += a * i + len(name)
    else:
        result += 1000
    print(log)
    return result


class Service:
    def __init__(self, name: str) -> None:
        self.name = name
        self.depth = 0
        with self.step("init"):
            self.ready = True

    @contextlib.contextmanager
    def step(self, what: str) -> Iterator[None]:
        self.depth += 1
        print("  " * self.depth + f"{self.name}: {what}")
        try:
            yield
        finally:
            self.depth -= 1

    def run(self, n: int) -> str:
        with self.step(f"run {n}"):
            if n > 0:
                return self.run(n - 1) + str(n)
            return "0"


@contextlib.contextmanager
def nested(log: list[str]) -> Iterator[int]:
    for i in range(3):
        if i == 1:
            with swallow(log, "inner") as box:
                yield i + len(box.items)
                log.append("back")


log: list[str] = []
for i in range(5):
    print(pick([0, 1, 2, 5], i, log))
print(log)
for n in (0, 3, 6, 7, 9):
    print(n, total(n))
service = Service("s")
print(service.run(3), service.depth, service.ready)
with nested(log) as number:
    print(number)
    raise IndexError("from outside")
print(log[-3:])


def text(value: str) -> str:
    with contextlib.nullcontext(value * 2) as twice:
        return twice + value


print(text("ab"))


@contextlib.contextmanager
def nothing(flag: bool) -> Iterator[int]:
    if flag:
        yield 1


try:
    with nothing(False) as one:
        print(one)
except RuntimeError as error:
    print("error:", error)
with nothing(True) as one:
    print(one)


def generic[T](xs: list[T]) -> T:
    with contextlib.nullcontext(xs) as ys, contextlib.nullcontext(ys[0]) as y:
        return y


print(generic([1, 2]), generic(["a"]), generic([Box([1])]))
