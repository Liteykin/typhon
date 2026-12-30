"""`Name[index]` for classes of another file that say what that is."""

import shelf
from shelf import Shelf


class Board(Shelf):
    pass


class Plain:
    pass


print(Shelf[3], Board[4], [Shelf[n] for n in range(2)])
print(shelf.Shelf.__class_getitem__(5))
