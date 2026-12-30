"""A number beyond 64 bits that is no key of the dictionary."""

import sys

one = len(sys.argv)
seen = {2**64 * one: 1, 5: 2**70}


def look(key: int) -> int:
    seen[key + 1] = key * 2**64
    return seen[key]


print(look(5))
print(look(2**65))
