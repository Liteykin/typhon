"""A condition that doesn't rule out one of the values of a `Literal`."""

from typing import Literal


def pick(number: Literal[1, 0]) -> None:
    chosen: Literal[1, 2, 3] = 3 if number == 0 else 2
    wrong: Literal[1, 2, 3] = 3 if chosen == 1 else number
    print(chosen, wrong)
