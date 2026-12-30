"""An `except` with a tuple in a generator: some of them take the end of the generator too."""

from collections.abc import Generator, Iterator


def closed() -> Generator[int]:
    try:
        yield 1
        yield 2
    except (ValueError, GeneratorExit):
        print("closed")
        raise


def others() -> Generator[int]:
    try:
        yield 1
    except (KeyError, TypeError):
        yield 2
    except ValueError:
        yield 3


def looped() -> Iterator[int]:
    try:
        yield 1
    except (KeyError, ValueError):
        yield 2


numbers = closed()
print(next(numbers))
numbers.close()
for number in others():
    print(number)
kept = others()
print(next(kept), kept.throw(TypeError()))
kept.close()
print(list(looped()))
