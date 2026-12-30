"""A small engine for regular expressions, which follows all ways through a pattern at the same time."""

from dataclasses import dataclass


@dataclass
class Chars:
    """One character that is in one of the ranges, or one that is in none of them."""

    ranges: list[tuple[str, str]]
    negated: bool = False

    def has(self, char: str) -> bool:
        for first, last in self.ranges:
            if first <= char <= last:
                return not self.negated
        return self.negated


@dataclass
class Sequence:
    parts: list[Node]


@dataclass
class Either:
    options: list[Node]


@dataclass
class Repeat:
    part: Node
    least: int
    most: int | None


type Node = Chars | Sequence | Either | Repeat

CLASSES = {
    "d": [("0", "9")],
    "s": [(" ", " "), ("\t", "\n")],
    "w": [("a", "z"), ("A", "Z"), ("0", "9"), ("_", "_")],
}


class Parser:
    def __init__(self, pattern: str) -> None:
        self.pattern = pattern
        self.at = 0

    def peek(self) -> str:
        return self.pattern[self.at] if self.at < len(self.pattern) else ""

    def take(self) -> str:
        char = self.peek()
        if char == "":
            raise ValueError(f"{self.pattern} ends too early")
        self.at += 1
        return char

    def accept(self, char: str) -> bool:
        if self.peek() != char:
            return False
        self.at += 1
        return True

    def parse(self) -> Node:
        node = self.either()
        if self.at < len(self.pattern):
            raise ValueError(f"{self.pattern} has an unexpected {self.peek()} at {self.at}")
        return node

    def either(self) -> Node:
        options = [self.sequence()]
        while self.accept("|"):
            options.append(self.sequence())
        return options[0] if len(options) == 1 else Either(options)

    def sequence(self) -> Node:
        parts: list[Node] = []
        while self.peek() not in ("", "|", ")"):
            parts.append(self.repeat())
        return Sequence(parts)

    def repeat(self) -> Node:
        node = self.single()
        while True:
            if self.accept("*"):
                node = Repeat(node, 0, None)
            elif self.accept("+"):
                node = Repeat(node, 1, None)
            elif self.accept("?"):
                node = Repeat(node, 0, 1)
            elif self.accept("{"):
                least = self.number()
                most = (None if self.peek() == "}" else self.number()) if self.accept(",") else least
                if not self.accept("}"):
                    raise ValueError(f"{self.pattern} needs a }} at {self.at}")
                node = Repeat(node, least, most)
            else:
                return node

    def number(self) -> int:
        digits = self.take()
        while self.peek().isdigit():
            digits += self.take()
        return int(digits)

    def single(self) -> Node:
        char = self.take()
        if char == "(":
            inner = self.either()
            if not self.accept(")"):
                raise ValueError(f"{self.pattern} needs a ) at {self.at}")
            return inner
        if char == "[":
            return self.brackets()
        if char == ".":
            return Chars([("\n", "\n")], negated=True)
        return Chars(self.escaped() if char == "\\" else [(char, char)])

    def escaped(self) -> list[tuple[str, str]]:
        char = self.take()
        return CLASSES.get(char, [(char, char)])

    def brackets(self) -> Node:
        negated = self.accept("^")
        ranges: list[tuple[str, str]] = []
        while not self.accept("]"):
            char = self.take()
            if char == "\\":
                ranges += self.escaped()
            else:
                ranges.append((char, self.take() if self.accept("-") else char))
        return Chars(ranges, negated)


@dataclass
class State:
    """Reads a character and goes on, or goes on in several ways at once without reading."""

    chars: Chars | None
    following: list[int]


FINAL = 0


class Machine:
    def __init__(self, pattern: str) -> None:
        self.states = [State(None, [])]
        self.entered = [0]
        self.steps = 0
        self.start = FINAL
        self.start = self.build(Parser(pattern).parse(), FINAL)

    def add(self, chars: Chars | None, following: list[int]) -> int:
        self.states.append(State(chars, following))
        self.entered.append(0)
        return len(self.states) - 1

    def build(self, node: Node, after: int) -> int:
        """Adds the states for a part of the pattern that goes on with `after`, and returns the first of them."""
        match node:
            case Chars():
                return self.add(node, [after])
            case Sequence(parts):
                for part in reversed(parts):
                    after = self.build(part, after)
                return after
            case Either(options):
                return self.add(None, [self.build(option, after) for option in options])
            case Repeat(part, least, most):
                end = after
                if most is None:
                    after = self.add(None, [end])
                    self.states[after].following.append(self.build(part, after))
                else:
                    for _ in range(most - least):
                        after = self.add(None, [self.build(part, after), end])
                for _ in range(least):
                    after = self.build(part, after)
                return after

    def enter(self, number: int, active: list[int]) -> None:
        if self.entered[number] == self.steps:
            return
        self.entered[number] = self.steps
        state = self.states[number]
        if state.chars is not None or number == FINAL:
            active.append(number)
            return
        for following in state.following:
            self.enter(following, active)

    def match_at(self, text: str, start: int) -> int:
        """The end of the longest match that starts here, or -1."""
        longest = -1
        self.steps += 1
        active: list[int] = []
        self.enter(self.start, active)
        for at in range(start, len(text) + 1):
            self.steps += 1
            following: list[int] = []
            for number in active:
                state = self.states[number]
                if state.chars is None:
                    longest = at
                elif at < len(text) and state.chars.has(text[at]):
                    self.enter(state.following[0], following)
            if not following:
                break
            active = following
        return longest

    def find_all(self, text: str) -> list[tuple[int, int]]:
        """The start and the end of all matches that don't overlap and aren't empty."""
        found: list[tuple[int, int]] = []
        at = 0
        while at < len(text):
            end = self.match_at(text, at)
            if end > at:
                found.append((at, end))
                at = end
            else:
                at += 1
        return found


WORDS = ["anna", "Bo Miles", "lee.wong@example.org", "sent", "to", '"no reply"', "at", "Mary Ann", "abbabb", "#ff8800"]


def generate(count: int) -> str:
    lines: list[str] = []
    state = 5
    for i in range(count):
        words = [f"{2020 + i % 7}-{i % 12 + 1:02}-{i % 28 + 1:02}"]
        for _ in range(8):
            state = (state * 1_103_515_245 + 12_345) % 2**31
            choice = (state >> 8) % 16
            words.append(WORDS[choice] if choice < len(WORDS) else f"{(state >> 12) % 5000 / 8 - 100}")
        lines.append(" ".join(words))
    return "\n".join(lines)


def main() -> None:
    text = generate(2000)
    patterns = [
        r"\d{4}-\d{2}-\d{2}",
        r"\w+(\.\w+)*@\w+(\.\w+)+",
        r"-?\d+(\.\d+)?",
        r"(a|b)*abb",
        r'"[^"]*"',
        r"[A-Z][a-z]+( [A-Z][a-z]+)+",
        r"#[0-9a-f]{3,6}",
        r"(sent|to|at)(\s(sent|to|at))+",
        r"(.*Ann.*){2,}",
    ]
    for pattern in patterns:
        machine = Machine(pattern)
        found = machine.find_all(text)
        total = sum([end - start for start, end in found])
        example = max([text[start:end] for start, end in found[:20]], key=len)
        print(f"{pattern}: {len(machine.states)} states, {len(found)} matches, {total} characters, {example[:40]}")
    for pattern in ["(a|b", "a{2", "[a-", "a)b"]:
        try:
            Machine(pattern)
        except ValueError as error:
            print(error)


main()
