"""The calls in the traceback of exceptions that came out of all kinds of code."""

import sys
from collections.abc import Iterator
from types import TracebackType


def names(trace: TracebackType | None) -> list[str]:
    found: list[str] = []
    while trace is not None:
        found.append(f"{trace.tb_frame.f_code.co_name}:{trace.tb_lineno}")
        trace = trace.tb_next
    return found


kept = ValueError("kept")
try:
    raise kept
except ValueError:
    pass
print(names(kept.__traceback__))
try:
    try:
        int(sys.argv[0])
    except ValueError:
        raise kept
except ValueError:
    print("again")
print(names(kept.__traceback__), repr(kept.__context__)[:30])


class Tree:
    def __init__(self, depth: int) -> None:
        self.depth = depth

    def down(self) -> int:
        if self.depth == 0:
            return [1, 2][len(sys.argv) + 5]
        return Tree(self.depth - 1).down()

    @property
    def deep(self) -> int:
        return self.down()


def numbers(limit: int) -> Iterator[int]:
    for number in range(limit):
        yield 10 // (2 - number)


def fails(which: int) -> int:
    match which:
        case 0:
            return Tree(3).down()
        case 1:
            return Tree(1).deep
        case 2:
            return sum(numbers(5))
        case 3:
            return sum([10 // n for n in [2, 1, 0]])
        case 4:
            return len(max(["a", "b"], key=lambda text: {"a": 1}[text]))
        case 5:
            try:
                return Tree(0).down()
            finally:
                which += 1
        case 6:
            try:
                return Tree(0).down()
            except IndexError as error:
                raise error
        case 7:
            try:
                return Tree(0).down()
            except IndexError:
                raise
        case 8:
            try:
                return Tree(0).down()
            except IndexError as error:
                raise KeyError(which) from error
        case _:
            assert which < 9, "too many"
    return 0


for which in range(10):
    try:
        print(fails(which))
    except Exception as error:
        print(which, type(error).__name__, names(error.__traceback__))
        if error.__context__ is not None:
            print("  ", names(error.__context__.__traceback__), error.__cause__ is error.__context__)
