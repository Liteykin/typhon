import sys
from collections.abc import Generator


def average() -> Generator[float, float, None]:
    total = 0.0
    count = 0
    mean = 0.0
    while True:
        value = yield mean
        total += value
        count += 1
        mean = total / count


def words(text) -> Generator[str, None, int]:
    for word in text.split():
        yield word
    return len(text)


def both(text):
    size = yield from words(text)
    print("size", size)


it = average()
next(it)
print(it.send(len(sys.argv) * 1.5), it.send(4.5))
for word in both("a b c"):
    print(word)
