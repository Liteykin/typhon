"""The variable of a loop that had no rounds."""

import sys


def last(items: list[str]) -> str:
    for item in items:
        pass
    return item


print(last(["a", "b"]))
print(last(sys.argv[9:]))
