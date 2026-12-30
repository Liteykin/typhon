"""Some of the changes that the messages suggest are for somebody who knows the program."""

import re
from collections.abc import Iterator


class Timer:
    def __enter__(self) -> "Timer":
        return self

    def __exit__(self, kind, error: BaseException, trace) -> None:
        print("done")


def count(up_to: int) -> int:
    for number in range(up_to):
        yield number


def word(text: str) -> str:
    found = re.search("[a-z]+", text)
    return found.group()


def same(a: str, b: str) -> bool:
    return a is b


def ratio(part: float) -> float:
    return part / 2


with Timer():
    print(word("12 abc"), list(count(3)), ratio(3))
print(same("a", "a") + "!" if len(word("x")) > 1 else "")
values: Iterator[int] = iter([1])
print(next(values))
