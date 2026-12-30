"""A reader and a writer for JSON, tried on a large generated document."""

from typing import NoReturn

type Json = None | bool | int | float | str | list[Json] | dict[str, Json]

ESCAPES = {'"': '"', "\\": "\\", "/": "/", "b": "\b", "f": "\f", "n": "\n", "r": "\r", "t": "\t"}
QUOTED = {'"': '\\"', "\\": "\\\\", "\n": "\\n", "\r": "\\r", "\t": "\\t"}


class Reader:
    def __init__(self, text: str) -> None:
        self.text = text
        self.at = 0

    def fail(self, message: str) -> NoReturn:
        raise ValueError(f"{message} at {self.at}")

    def peek(self) -> str:
        while self.at < len(self.text) and self.text[self.at] in " \n\r\t":
            self.at += 1
        if self.at == len(self.text):
            self.fail("unexpected end")
        return self.text[self.at]

    def expect(self, char: str) -> None:
        if self.peek() != char:
            self.fail(f"expected {char}")
        self.at += 1

    def document(self) -> Json:
        value = self.value()
        if self.text[self.at :].strip():
            self.fail("unexpected text")
        return value

    def value(self) -> Json:
        match self.peek():
            case "{":
                return self.object()
            case "[":
                return self.array()
            case '"':
                return self.string()
            case "n":
                return self.word("null", None)
            case "t":
                return self.word("true", True)
            case "f":
                return self.word("false", False)
            case _:
                return self.number()

    def word(self, word: str, value: bool | None) -> bool | None:
        if self.text[self.at : self.at + len(word)] != word:
            self.fail("unknown word")
        self.at += len(word)
        return value

    def number(self) -> int | float:
        start = self.at
        while self.at < len(self.text) and self.text[self.at] in "+-.0123456789eE":
            self.at += 1
        digits = self.text[start : self.at]
        if not digits:
            self.fail("expected a value")
        return float(digits) if "." in digits or "e" in digits or "E" in digits else int(digits)

    def string(self) -> str:
        self.expect('"')
        parts: list[str] = []
        start = self.at
        while self.at < len(self.text):
            char = self.text[self.at]
            self.at += 1
            if char == '"':
                parts.append(self.text[start : self.at - 1])
                return "".join(parts)
            if char == "\\":
                parts.append(self.text[start : self.at - 1])
                parts.append(self.escape())
                start = self.at
        self.fail("unexpected end")

    def escape(self) -> str:
        char = self.text[self.at] if self.at < len(self.text) else ""
        if char == "u":
            self.at += 5
            return chr(int(self.text[self.at - 4 : self.at], 16))
        if char not in ESCAPES:
            self.fail("unknown escape")
        self.at += 1
        return ESCAPES[char]

    def array(self) -> list[Json]:
        self.expect("[")
        items: list[Json] = []
        while self.peek() != "]":
            if items:
                self.expect(",")
            items.append(self.value())
        self.at += 1
        return items

    def object(self) -> dict[str, Json]:
        self.expect("{")
        members: dict[str, Json] = {}
        while self.peek() != "}":
            if members:
                self.expect(",")
            key = self.string()
            self.expect(":")
            members[key] = self.value()
        self.at += 1
        return members


def quote(text: str) -> str:
    return '"' + "".join([QUOTED.get(char, char) for char in text]) + '"'


def write(value: Json, parts: list[str]) -> None:
    match value:
        case None:
            parts.append("null")
        case bool():
            parts.append("true" if value else "false")
        case int() | float():
            parts.append(str(value))
        case str():
            parts.append(quote(value))
        case list():
            parts.append("[")
            for i, item in enumerate(value):
                if i > 0:
                    parts.append(",")
                write(item, parts)
            parts.append("]")
        case dict():
            parts.append("{")
            for i, (key, item) in enumerate(value.items()):
                if i > 0:
                    parts.append(",")
                parts.append(quote(key))
                parts.append(":")
                write(item, parts)
            parts.append("}")


def to_text(value: Json) -> str:
    parts: list[str] = []
    write(value, parts)
    return "".join(parts)


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def below(self, limit: int) -> int:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return (self.state >> 8) % limit


NAMES = ["Ada", "Bjørn", "Chloé", "Dmitri", "Eun-ji", "Farid", "Grace", "Hiro"]
NOTES = ["", "said \"hello\"", "first line\nsecond line", "path C:\\data\\new", "tab\tseparated", "plain words"]
TAGS = ["admin", "beta", "customer", "daily", "editor"]


def person(number: int, random: Random) -> Json:
    street: Json = {"city": f"Town {random.below(50)}", "number": random.below(200) + 1}
    return {
        "active": random.below(3) > 0,
        "address": street if random.below(4) > 0 else None,
        "balance": random.below(1_000_000) / 100 - 2500.0,
        "id": number,
        "name": f"{NAMES[random.below(len(NAMES))]} {random.below(10_000)}",
        "note": NOTES[random.below(len(NOTES))],
        "scores": [random.below(100) for _ in range(random.below(8))],
        "tags": [tag for tag in TAGS if random.below(3) == 0],
    }


def depth(value: Json) -> int:
    if isinstance(value, dict):
        return 1 + max([depth(item) for item in value.values()], default=0)
    if isinstance(value, list):
        return 1 + max([depth(item) for item in value], default=0)
    return 0


def total(value: Json, key: str) -> float:
    """The sum of all numbers that are stored under a key, at any depth."""
    if isinstance(value, list):
        return sum([total(item, key) for item in value], 0.0)
    if not isinstance(value, dict):
        return 0.0
    found = value.get(key)
    here = float(found) if isinstance(found, int | float) else 0.0
    return here + sum([total(item, key) for item in value.values()], 0.0)


def main() -> None:
    random = Random(2024)
    document: Json = {"count": 8000, "people": [person(i, random) for i in range(8000)]}
    text = to_text(document)
    print(len(text), text[:160])
    for _ in range(10):
        copy = Reader(text).document()
        same = copy == document and to_text(copy) == text
        print("same" if same else "different", depth(copy), round(total(copy, "balance"), 2))
    for sample in ['["caf\\u00e9", 1.50, true]', '{"a": 1', '["open', "[1, 2, oops]", '["\\x"]', "[1] 2"]:
        try:
            print(to_text(Reader(sample).document()))
        except ValueError as error:
            print(error)


main()
