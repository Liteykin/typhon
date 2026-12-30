"""A loop gives a new value to a name that had an object with a `__del__`."""
import asyncio
from collections.abc import AsyncIterator, Iterator


class D:
    def __init__(self, n: int) -> None:
        self.n = n

    def __del__(self) -> None:
        print("  end", self.n)


def count(most: int) -> Iterator[int]:
    for number in range(most):
        yield number


def over_text() -> None:
    x = D(1)
    print(x.n)
    for x in "ab":
        print(x)
    print("done")


def over_nothing(words: list[str]) -> None:
    x = D(2)
    print(x.n)
    for x in words:
        print(x)
    else:
        print("no more")
    print("done")


def over_numbers(most: int) -> None:
    x = D(3)
    print(x.n)
    for x in range(most):
        if x == 1:
            continue
        if x == 3:
            break
        print(x)
    print("done")


def over_a_generator(most: int) -> None:
    x = D(4)
    print(x.n)
    for x in count(most):
        if x == 2:
            break
        print(x)
    print("done")


def over_pairs() -> None:
    a = D(5)
    b = D(6)
    print(a.n, b.n)
    for a, b in enumerate("xy"):
        print(a, b)
    a = D(7)
    print(a.n)
    for a, b in zip([1.5], {"k": 1}):
        print(a, b)
    print("done")


def over_parts() -> None:
    x = D(8)
    print(x.n)
    for x in (1, 2):
        print(x)
    x = D(9)
    print(x.n)
    for x in {"k": 1}:
        print(x)
    x = D(10)
    print(x.n)
    for x in reversed([1, 2]):
        print(x)


def nested() -> None:
    for x in range(2):
        print(x)
        x = D(20 + x)
        for x in "a":
            print(x)
        x = D(30)
        print(x.n)
    print("done")


def objects() -> None:
    x = 1
    print(x)
    for x in [D(40), D(41)]:
        print(x.n)
    x = "text"
    print(x)
    for x in count(1):
        print(x)


def waiting(most: int) -> Iterator[str]:
    x = D(50)
    print(x.n)
    for x in range(most):
        yield str(x)
    x = D(51)
    yield str(x.n)
    for x in "ab":
        yield x


async def give() -> AsyncIterator[int]:
    yield 1
    await asyncio.sleep(0)
    yield 2


async def later() -> None:
    x = D(60)
    print(x.n)
    async for x in give():
        print(x)
    print("done")


over_text()
over_nothing([])
over_nothing(["a"])
over_numbers(0)
over_numbers(5)
over_a_generator(0)
over_a_generator(4)
over_pairs()
over_parts()
nested()
objects()
print(list(waiting(0)), list(waiting(2)))
for text in waiting(3):
    print(text)
    break
asyncio.run(later())
x = D(70)
print(x.n)
for x in "ab":
    print(x)
print("end")
