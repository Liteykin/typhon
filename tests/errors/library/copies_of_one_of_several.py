"""`copy.copy` of something that can be a queue or a list."""

import copy
from collections import deque


def copied(either: deque[int] | list[int]) -> None:
    print(copy.copy(either))


copied([1])
