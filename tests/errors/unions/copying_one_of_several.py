"""`copy.copy` of an object with a `__copy__` where there can be something else."""

import copy
from collections import deque


def copies(row: deque[int], either: deque[int] | list[int], maybe: deque[int] | None) -> None:
    print(copy.copy(row), copy.copy(maybe))
    print(copy.copy(either))


copies(deque([1]), [2], None)
