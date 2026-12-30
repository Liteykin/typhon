"""Named tuples without types."""
import sys
from collections import deque, namedtuple

# A step from one field to another.
Move = namedtuple("Move", "start end piece")
Entry = namedtuple("Entry", ["lower", "upper"], defaults=(0, 0))
SIZE = 8
Step = namedtuple(
    "Step",
    "number, name, note",
    defaults=[None],
)

Size = namedtuple("Size", ("width", "height"), rename=True); print("sized")


class Position(namedtuple("Position", "board score")):
    """A board and what it is worth."""
    __slots__ = ()

    def moves(self):
        for start, piece in enumerate(self.board):
            if piece != ".":
                yield Move(start, start + 1, piece)

    def move(self, move):
        start, end, piece = move
        board = self.board[:start] + "." + piece + self.board[end + 1 :]
        return self._replace(board=board, score=self.score + self.value(move))

    def value(self, move):
        return SIZE - move.end


class Pair(namedtuple("Pair", "left right")):
    pass


class Named(namedtuple("Named", "name size")): pass


class Point(namedtuple("Point", "x y")):
    # The start of everything.
    ORIGIN = 0

    @property
    def length(self):
        return abs(self.x) + abs(self.y)


def best(entries):
    return max(entries, key=lambda entry: entry.upper)


def sizes(all):
    return {Size(w, h): w * h for w, h in all}


position = Position("k..q....", 0)
while (moves := list(position.moves()))[0].start < 3:
    print(position, moves[0], moves[0] == (0, 1, "k"))
    position = position.move(moves[0])
print(position.score, len(moves), Move._fields)
print(best([Entry(1, 5), Entry(upper=7), Entry()]), Entry._field_defaults)
steps = deque([Step(1, "a"), Step(2, "b", "last")])
print(steps[0], [step.note for step in steps if step.note is not None], file=sys.stdout)
print(sizes([(1, 2), (3, 4)])[Size(3, 4)], sizes([(1, 2)]))
print(Pair("a", 2.5), Pair("b", 1), Named("n", (1, 2)))
print(Point(3, -4).length, Point(1, 2) < Point(1, 3), sorted([Point(2, 1), Point(1, 2)]))
print(Point(1, 2)._asdict(), Point._make([4, 5]))
