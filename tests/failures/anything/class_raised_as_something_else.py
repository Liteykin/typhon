# Only an exception can be raised, whatever an `Any` says.
import sys
from typing import Any

kinds: list[Any] = [ValueError("first"), 5, "text"]


def fail(place: int) -> None:
    raise kinds[place]


try:
    fail(0)
except ValueError as error:
    print(error)
fail(len(sys.argv))
