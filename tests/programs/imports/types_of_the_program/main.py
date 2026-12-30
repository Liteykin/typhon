"""A file that is only there for its types imports the program itself, which never happens while it runs."""

from __future__ import annotations

import shapes


class Room:
    def __init__(self, size: int) -> None:
        self.size = size


print(shapes.area(Room(5)))
