"""Several generators at the same time, each asked for one item after the other."""

from collections.abc import Iterator


def count(end: int) -> Iterator[int]:
    for number in range(end):
        print("count", number)
        yield number


def words() -> Iterator[str]:
    print("start")
    yield "a"
    print("between")
    yield "b"
    print("end")


class Pair:
    def __init__(self, first: int, second: int) -> None:
        self.first, self.second = first, second

    def __iter__(self) -> Iterator[int]:
        yield self.first
        yield self.second


for number, word in zip(count(5), words()):
    print(number, word)
for word, number in zip(words(), count(5)):
    print(word, number)
print(list(zip(count(2), count(3), words())))
print([pair for pair in zip(enumerate(words(), 5), enumerate(count(3)))])
for place, (first, second) in enumerate(zip(words(), words())):
    if place == 1:
        break
print(dict(zip(words(), count(2))), list(zip(Pair(1, 2), Pair(3, 4), Pair(5, 6))))
