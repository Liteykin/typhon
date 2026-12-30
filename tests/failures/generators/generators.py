"""Generators that end early, fail, and clean up."""

from collections.abc import Iterator


class Manager:
    def __init__(self, name: str) -> None:
        self.name = name

    def __enter__(self) -> str:
        print("enter", self.name)
        return self.name

    def __exit__(self, kind: object, error: object, trace: object) -> None:
        print("exit", self.name, kind is None)


def guarded(n: int) -> Iterator[int]:
    try:
        for i in range(n):
            print("give", i)
            yield i
        print("no more")
    finally:
        print("cleaned", n)


def managed(n: int) -> Iterator[int]:
    with Manager(f"m{n}") as name:
        for i in range(n):
            yield i + len(name)


def outer(n: int) -> Iterator[int]:
    try:
        for x in guarded(n):
            yield x * 2
    finally:
        print("outer done")


def fails(n: int) -> Iterator[int]:
    for i in range(n):
        if i == 2:
            raise ValueError(f"at {i}")
        yield i


def recovers(texts: list[str]) -> Iterator[int]:
    for text in texts:
        try:
            yield int(text)
        except ValueError:
            yield -1


def careful(items: list[int]) -> Iterator[int]:
    for item in items:
        try:
            yield 10 // item
        except ZeroDivisionError as error:
            print("caught", error)
            yield 0
            print("after", error)


def check(x: int) -> int:
    if x == 3:
        raise KeyError(x)
    return x


def find(wanted: int) -> int:
    for x in guarded(5):
        if x == wanted:
            return x * 100
    return -1


def find_managed(wanted: int) -> str:
    for x in outer(4):
        try:
            if x == wanted:
                return f"found {x}"
        finally:
            print("round", x)
    return "nothing"


def body_fails() -> int:
    seen = 0
    try:
        for x in guarded(6):
            seen = x
            check(x)
    except KeyError as error:
        print("body", error, seen)
    return seen


def generator_fails() -> int:
    total = 5
    try:
        for x in fails(4):
            total += x
            print("total", total)
    except ValueError as error:
        print("generator", error, total)
    return total


class Numbers:
    def __init__(self, bad: int) -> None:
        self.i = 0
        self.bad = bad

    def __iter__(self) -> "Numbers":
        return self

    def __next__(self) -> int:
        self.i += 1
        if self.i == self.bad:
            raise ValueError("bad number")
        if self.i > 5:
            raise StopIteration()
        return self.i


def main() -> None:
    for x in guarded(2):
        print("got", x)
    for x in guarded(3):
        if x == 1:
            break
    else:
        print("never")
    print(find(2), find(9))
    print(find_managed(4))
    print(find_managed(5))
    print(body_fails(), generator_fails())
    print(list(recovers(["1", "x", "3"])))
    for y in careful([5, 0, 2]):
        print("y", y)
    for x in managed(2):
        print("in", x)
    for x in managed(3):
        print("in", x)
        if x == 3:
            break
    print(any(x > 1 for x in guarded(4)))
    print(any(guarded(3)))
    print(next(guarded(3)))
    try:
        print([check(x) for x in guarded(5)])
    except KeyError as error:
        print("list", error)
    try:
        print([check(x) for x in managed(5)])
    except KeyError as error:
        print("sum", error)
    count = 0
    for n in Numbers(9):
        count += n
    print(count)
    try:
        for n in Numbers(3):
            count += n
    except ValueError as error:
        print(error, count)
    try:
        next(fails(0))
    except StopIteration:
        print("stopped")
    for x in outer(3):
        for y in outer(2):
            if y == 2:
                break
            print("both", x, y)
        if x == 2:
            break
    for x in guarded(4):
        check(x)


main()
