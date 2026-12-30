"""`copy.copy` of queues, also where it can be `None`."""

from collections import deque
import copy


def copies(maybe: deque[int] | None, sure: deque[int]) -> None:
    one = copy.copy(sure)
    one.append(5)
    print(sure, one, copy.copy(maybe))


copies(None, deque([2]))
copies(deque([3]), deque(maxlen=None))
