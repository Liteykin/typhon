"""`MemoryError` for objects that no computer has enough memory for."""

import sys
from collections.abc import Callable

huge = 10**18 + len(sys.argv)


def refused(what: str, make: Callable[[int], int], size: int) -> None:
    try:
        print(what, make(size))
    except MemoryError as error:
        print(what, repr(error), error.args)
    except OverflowError as error:
        print(what, "OverflowError", error)


for size in (3, huge):
    refused("list", lambda n: len([0] * n), size)
    refused("texts in a list", lambda n: len(["a", "b"] * n), size)
    refused("tuple", lambda n: len((1, 2) * n), size)
    refused("range", lambda n: len(list(range(n))), size)
    refused("text", lambda n: len("ab" * n), size)
    refused("bytes", lambda n: len(b"a" * n), size)
    refused("zeros", lambda n: len(bytes(n)), size)
    refused("bytearray", lambda n: len(bytearray(n)), size)
    refused("ljust", lambda n: len("a".ljust(n)), size)
    refused("zfill", lambda n: len("1".zfill(n)), size)
refused("too many", lambda n: len([0] * n), 2**70)
try:
    print(len([0] * huge))
except Exception as error:
    print(type(error).__name__, isinstance(error, MemoryError))
try:
    raise MemoryError("mine", 1)
except MemoryError as error:
    print(error)
try:
    try:
        print("a" * huge)
    except OverflowError:
        print("something else")
    finally:
        print("last")
except (MemoryError, ValueError):
    print("found")
