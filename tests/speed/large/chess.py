"""Counts the positions that a game of chess can reach from a few boards, by playing every legal move."""

from typing import NamedTuple

PAWN, KNIGHT, BISHOP, ROOK, QUEEN, KING = 1, 2, 3, 4, 5, 6
LETTERS = ".pnbrqk"

STRAIGHT = (-16, -1, 1, 16)
DIAGONAL = (-17, -15, 15, 17)
AROUND = STRAIGHT + DIAGONAL
JUMPS = (-33, -31, -18, -14, 14, 18, 31, 33)
STEPS = {KNIGHT: JUMPS, BISHOP: DIAGONAL, ROOK: STRAIGHT, QUEEN: AROUND, KING: AROUND}

# Which rights to castle are lost when something moves from or to a corner or a king's square.
CASTLING = {"K": 1, "Q": 2, "k": 4, "q": 8}
LOST = {4: 3, 7: 1, 0: 2, 116: 12, 119: 4, 112: 8}


class Move(NamedTuple):
    start: int
    target: int
    promotion: int = 0


class Undo(NamedTuple):
    captured: int
    rights: int
    passing: int


class Position:
    """A board of 16 times 8 squares, where a bit of 0x88 is set for all that are outside.

    White's pieces are positive and black's negative. `passing` is the square that a pawn just jumped over.
    """

    def __init__(self, description: str) -> None:
        board, side, rights, passing = description.split()
        self.squares = [0] * 128
        for row, text in enumerate(board.split("/")):
            at = 16 * (7 - row)
            for char in text:
                if char.isdigit():
                    at += int(char)
                else:
                    kind = LETTERS.index(char.lower())
                    self.squares[at] = kind if char.isupper() else -kind
                    at += 1
        self.side = 1 if side == "w" else -1
        self.rights = sum([CASTLING[right] for right in rights if right != "-"])
        self.passing = -1 if passing == "-" else ord(passing[0]) - ord("a") + 16 * (int(passing[1]) - 1)

    def __str__(self) -> str:
        rows: list[str] = []
        for start in range(112, -1, -16):
            row = self.squares[start : start + 8]
            rows.append(" ".join([LETTERS[piece].upper() if piece > 0 else LETTERS[-piece] for piece in row]))
        return "\n".join(rows)

    def attacked(self, square: int, side: int) -> bool:
        """Whether a side could capture something on a square."""
        for step in (15, 17):
            start = square - side * step
            if not start & 0x88 and self.squares[start] == side * PAWN:
                return True
        for step in JUMPS:
            start = square + step
            if not start & 0x88 and self.squares[start] == side * KNIGHT:
                return True
        for kind, steps in ((ROOK, STRAIGHT), (BISHOP, DIAGONAL)):
            for step in steps:
                start = square + step
                if not start & 0x88 and self.squares[start] == side * KING:
                    return True
                while not start & 0x88 and self.squares[start] == 0:
                    start += step
                if not start & 0x88 and self.squares[start] in (side * kind, side * QUEEN):
                    return True
        return False

    def moves(self) -> list[Move]:
        """All moves of the side to play, also those that leave its king attacked."""
        moves: list[Move] = []
        for start, piece in enumerate(self.squares):
            kind = piece * self.side
            if kind == PAWN:
                self.add_pawn_moves(start, moves)
            elif kind > 0:
                for step in STEPS[kind]:
                    target = start + step
                    while not target & 0x88 and self.squares[target] * self.side <= 0:
                        moves.append(Move(start, target))
                        if self.squares[target] != 0 or kind in (KNIGHT, KING):
                            break
                        target += step
                if kind == KING:
                    self.add_castling(start, moves)
        return moves

    def add_pawn_moves(self, start: int, moves: list[Move]) -> None:
        ahead = start + 16 * self.side
        targets: list[int] = []
        if self.squares[ahead] == 0:
            targets.append(ahead)
            jump = ahead + 16 * self.side
            if start >> 4 == (1 if self.side > 0 else 6) and self.squares[jump] == 0:
                targets.append(jump)
        for target in (ahead - 1, ahead + 1):
            if not target & 0x88 and (self.squares[target] * self.side < 0 or target == self.passing):
                targets.append(target)
        for target in targets:
            if target >> 4 in (0, 7):
                moves += [Move(start, target, kind) for kind in (QUEEN, ROOK, BISHOP, KNIGHT)]
            else:
                moves.append(Move(start, target))

    def add_castling(self, king: int, moves: list[Move]) -> None:
        short, long = (1, 2) if self.side > 0 else (4, 8)
        if self.rights & short and not any(self.squares[king + 1 : king + 3]) and self.is_safe(king, king + 1):
            moves.append(Move(king, king + 2))
        if self.rights & long and not any(self.squares[king - 3 : king]) and self.is_safe(king, king - 1):
            moves.append(Move(king, king - 2))

    def is_safe(self, king: int, neighbour: int) -> bool:
        return not self.attacked(king, -self.side) and not self.attacked(neighbour, -self.side)

    def play(self, move: Move) -> Undo:
        start, target, promotion = move
        undo = Undo(self.squares[target], self.rights, self.passing)
        piece = self.squares[start]
        self.squares[start] = 0
        self.squares[target] = promotion * self.side if promotion else piece
        self.passing = -1
        if abs(piece) == PAWN:
            if target == undo.passing:
                self.squares[target - 16 * self.side] = 0
            elif abs(target - start) == 32:
                self.passing = (start + target) // 2
        elif abs(piece) == KING and abs(target - start) == 2:
            corner = start + 3 if target > start else start - 4
            self.squares[(start + target) // 2] = self.squares[corner]
            self.squares[corner] = 0
        self.rights &= ~(LOST.get(start, 0) | LOST.get(target, 0))
        self.side = -self.side
        return undo

    def take_back(self, move: Move, undo: Undo) -> None:
        start, target, promotion = move
        self.side = -self.side
        piece = PAWN * self.side if promotion else self.squares[target]
        self.squares[start] = piece
        self.squares[target], self.rights, self.passing = undo
        if abs(piece) == PAWN and target == self.passing:
            self.squares[target - 16 * self.side] = -PAWN * self.side
        elif abs(piece) == KING and abs(target - start) == 2:
            corner = start + 3 if target > start else start - 4
            self.squares[corner] = self.squares[(start + target) // 2]
            self.squares[(start + target) // 2] = 0

    def count(self, depth: int) -> int:
        """How many different games of this length can follow."""
        if depth == 0:
            return 1
        total = 0
        for move in self.moves():
            undo = self.play(move)
            king = self.squares.index(-self.side * KING)
            if not self.attacked(king, self.side):
                total += self.count(depth - 1)
            self.take_back(move, undo)
        return total


def main() -> None:
    games = [
        ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -", 4),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -", 3),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -", 5),
        ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -", 3),
    ]
    for description, depth in games:
        position = Position(description)
        print(description, *[position.count(i) for i in range(1, depth + 1)])
    print(Position(games[1][0]))


main()
