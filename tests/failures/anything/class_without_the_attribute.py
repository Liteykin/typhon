# A class in an `Any` that doesn't have what another one has.
import sys
from typing import Any


class Circle:
    corners = 0


class Square:
    wide = 4


def read(kind: Any) -> int:
    return kind.corners


print(read(Circle))
print(read(Square if len(sys.argv) > 0 else Circle))
