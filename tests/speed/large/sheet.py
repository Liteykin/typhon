"""A spreadsheet: formulas over cells and ranges, where a change computes only the cells that depend on it."""

from collections.abc import Iterator
from dataclasses import dataclass, field
from typing import NamedTuple


class Place(NamedTuple):
    column: int
    row: int


@dataclass
class Number:
    value: float


@dataclass
class Reference:
    place: Place


@dataclass
class Area:
    first: Place
    last: Place

    def places(self) -> list[Place]:
        rows = range(self.first.row, self.last.row + 1)
        return [Place(column, row) for column in range(self.first.column, self.last.column + 1) for row in rows]


@dataclass
class Binary:
    operator: str
    left: Formula
    right: Formula


@dataclass
class Function:
    name: str
    arguments: list[Formula]


type Formula = Number | Reference | Area | Binary | Function


class CellError(Exception):
    """What a cell shows instead of a number."""


LEVELS = {"<": 1, ">": 1, "+": 2, "-": 2, "*": 3, "/": 3}


class Parser:
    def __init__(self, text: str) -> None:
        self.text = text.replace(" ", "") + "\n"
        self.at = 0

    def parse(self) -> Formula:
        formula = self.binary(1)
        if self.text[self.at] != "\n":
            raise CellError("#SYNTAX")
        return formula

    def accept(self, char: str) -> bool:
        if self.text[self.at] != char:
            return False
        self.at += 1
        return True

    def binary(self, lowest: int) -> Formula:
        left = self.operand()
        while (level := LEVELS.get(self.text[self.at], 0)) >= lowest:
            operator = self.text[self.at]
            self.at += 1
            left = Binary(operator, left, self.binary(level + 1))
        return left

    def operand(self) -> Formula:
        if self.accept("("):
            inner = self.binary(1)
            if not self.accept(")"):
                raise CellError("#SYNTAX")
            return inner
        start = self.at
        while self.text[self.at].isalnum() or self.text[self.at] == ".":
            self.at += 1
        word = self.text[start : self.at]
        if word[:1].isdigit():
            return Number(float(word))
        if self.accept("("):
            arguments = [self.binary(1)]
            while self.accept(","):
                arguments.append(self.binary(1))
            if not self.accept(")"):
                raise CellError("#SYNTAX")
            return Function(word, arguments)
        if self.accept(":"):
            start = self.at
            while self.text[self.at].isalnum():
                self.at += 1
            return Area(locate(word), locate(self.text[start : self.at]))
        return Reference(locate(word))


def locate(name: str) -> Place:
    if not "A" <= name[:1] <= "Z" or not name[1:].isdigit():
        raise CellError("#SYNTAX")
    return Place(ord(name[0]) - ord("A"), int(name[1:]) - 1)


def sources(formula: Formula) -> Iterator[Place]:
    """All places that a formula reads."""
    match formula:
        case Reference(place):
            yield place
        case Area():
            yield from formula.places()
        case Binary(_, left, right):
            yield from sources(left)
            yield from sources(right)
        case Function(_, arguments):
            for argument in arguments:
                yield from sources(argument)
        case Number():
            pass


def calculate(operator: str, left: float, right: float) -> float:
    match operator:
        case "+":
            return left + right
        case "-":
            return left - right
        case "*":
            return left * right
        case "<":
            return 1.0 if left < right else 0.0
        case ">":
            return 1.0 if left > right else 0.0
    if right == 0.0:
        raise CellError("#ZERO")
    return left / right


def summarize(name: str, values: list[float]) -> float:
    match name:
        case "SUM":
            return sum(values, 0.0)
        case "MIN":
            return min(values)
        case "MAX":
            return max(values)
        case "COUNT":
            return float(len(values))
        case "AVERAGE":
            return sum(values, 0.0) / len(values)
    raise CellError("#NAME")


@dataclass
class Cell:
    formula: Formula | None = None
    value: float = 0.0
    error: str = ""
    readers: set[Place] = field(default_factory=set)


class Sheet:
    def __init__(self) -> None:
        self.cells: dict[Place, Cell] = {}
        self.computed = 0

    def cell(self, place: Place) -> Cell:
        if place not in self.cells:
            self.cells[place] = Cell()
        return self.cells[place]

    def write(self, name: str, text: str) -> None:
        here = locate(name)
        cell = self.cell(here)
        later = self.dependents(here)
        if cell.formula is not None:
            for source in sources(cell.formula):
                self.cells[source].readers.discard(here)
        cell.formula, cell.value, cell.error = None, 0.0, ""
        try:
            if text.startswith("="):
                cell.formula = self.connect(here, Parser(text[1:]).parse(), set(later))
            else:
                cell.value = float(text)
        except CellError as error:
            cell.error = str(error)
        for reader in later:
            self.compute(self.cells[reader])

    def connect(self, here: Place, formula: Formula, later: set[Place]) -> Formula:
        """Tells the sources of a formula who reads them, unless one of them depends on this cell itself."""
        places = list(sources(formula))
        if any(source in later for source in places):
            raise CellError("#CYCLE")
        for source in places:
            self.cell(source).readers.add(here)
        return formula

    def dependents(self, start: Place) -> list[Place]:
        """A cell and all that depend on it, each one after everything that it reads."""
        seen: set[Place] = set()
        finished: list[Place] = []

        def visit(place: Place) -> None:
            seen.add(place)
            for reader in self.cells[place].readers:
                if reader not in seen:
                    visit(reader)
            finished.append(place)

        visit(start)
        return finished[::-1]

    def compute(self, cell: Cell) -> None:
        if cell.formula is None:
            return
        self.computed += 1
        try:
            cell.value, cell.error = self.evaluate(cell.formula), ""
        except CellError as error:
            cell.value, cell.error = 0.0, str(error)

    def value(self, place: Place) -> float:
        cell = self.cells[place]
        if cell.error:
            raise CellError(cell.error)
        return cell.value

    def evaluate(self, formula: Formula) -> float:
        match formula:
            case Number(value):
                return value
            case Reference(place):
                return self.value(place)
            case Binary(operator, left, right):
                return calculate(operator, self.evaluate(left), self.evaluate(right))
            case Function("IF", [condition, then, otherwise]):
                return self.evaluate(then if self.evaluate(condition) != 0.0 else otherwise)
            case Function(name, arguments):
                return summarize(name, [value for argument in arguments for value in self.values(argument)])
            case Area():
                raise CellError("#VALUE")

    def values(self, formula: Formula) -> list[float]:
        if isinstance(formula, Area):
            return [self.value(place) for place in formula.places()]
        return [self.evaluate(formula)]

    def show(self, name: str) -> str:
        cell = self.cells[locate(name)]
        return cell.error or f"{cell.value:.2f}"


ROWS = 100


def main() -> None:
    sheet = Sheet()
    state = 11
    for row in range(1, ROWS + 1):
        sheet.write(f"A{row}", str(row * 37 % 101))
        sheet.write(f"B{row}", str(row * 53 % 89 / 4))
        sheet.write(f"C{row}", f"=A{row} * B{row}")
        sheet.write(f"D{row}", f"=SUM(C1:C{row})")
        sheet.write(f"E{row}", f"=D{row} / COUNT(C1:C{row}) + MIN(A{row}:C{row})")
        sheet.write(f"F{row}", f"=IF(A{row} > B{row} * 4, MAX(A{row}, B{row}, 50), E{row} - (A{row} + 1) / 2)")
        sheet.write(f"G{row}", f"=AVERAGE(F{max(row - 9, 1)}:F{row}) + G{row - 1} / 2" if row > 1 else "=F1")
    for _ in range(1500):
        state = (state * 1_103_515_245 + 12_345) % 2**31
        sheet.write(f"{'AB'[(state >> 8) % 2]}{(state >> 9) % ROWS + 1}", str((state >> 16) % 1000 / 8))
    for row in (1, 2, 3, ROWS // 2, ROWS):
        print(*[f"{sheet.show(f'{column}{row}'):>10}" for column in "ABCDEFG"])
    print(f"{len(sheet.cells)} cells, {sheet.computed} times computed")
    for formula in ("=G9 / (A1 - A1)", "=SUM(A1:G9", "=H3 + 1", "=SQRT(A1)", "=A1:A9", "=2 * (3 + 4) - 1"):
        sheet.write("H1", formula)
        sheet.write("H2", "=H1 + 1")
        sheet.write("H3", "=H2 * 2")
        print(f"{formula:<17} {sheet.show('H1'):>8} {sheet.show('H3'):>8}")


main()
