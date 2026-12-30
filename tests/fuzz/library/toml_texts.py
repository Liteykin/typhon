import sys
import tomllib
from random import Random

numbers = Random(int(sys.argv[1]))
KEYS = ["a", "b", "c", "a.b", "b.a", "a.b.c", "'a'", '"b"', "a . c", "-1", "1.2", '"\\u0061"', "é", ""]
VALUES = [
    "1", "-17", "+0", "0", "007", "1_000", "1__0", "0xDEAD_beef", "0o17", "0b1_01", "0b2", "1.5", "-0.0", "1e3", "6.02E+23", "1.", "nan", "-inf",
    "true", "false", "maybe", "'x\\n'", '"x\\n\\t\\"q\\""', '"\\x41\\u00e9\\U0001F600"', '"\\z"', '"""\none\\\n   two"""', "'''\nx'y'''''",
    '""""q"""""', "1979-05-27", "1979-05-27T07:32:00Z", "1979-05-27 07:32:00.999999999-07:00", "1979-02-30", "07:32:00.5", "07:32", "24:00:00",
    "1979-05-27t07:32", "1979-05-27 ", "[]", "[1, 2,]", "[ 1\n, # x\n 'a' ]", "[[1], {a = 1}]", "{}", "{a = 1, b.c = 2}", "{a.b = 1, a.c = 2}",
    "{a = {b = 1}, a.c = 2}", "{\n a = 1,\n}", "[1 2]", "{a = 1", "[", '"', "", "\x01", "'\x01'",
]
SPACES = ["", " ", "\t", " # note", " # \x02", "\r", "x"]


def line() -> str:
    kind = numbers.random()
    key = numbers.choice(KEYS[:9] if numbers.random() < 0.9 else KEYS)
    space = numbers.choice(SPACES[:4] if numbers.random() < 0.95 else SPACES)
    if kind < 0.15:
        return f"[{key}]{space}"
    if kind < 0.3:
        return f"[[{key}]]{space}"
    if kind < 0.95:
        return f"{key} = {numbers.choice(VALUES)}{space}"
    return numbers.choice(["", "# only a note", "=", "[a", "[[a]", "a", "a.", "]", "a = 1 b = 2", "\\"])


for _ in range(1500):
    end = numbers.choice(["\n", "\n", "\r\n"])
    text = end.join([line() for _ in range(numbers.randrange(1, 7))])
    if numbers.random() < 0.2 and text:
        place = numbers.randrange(len(text))
        text = text[:place] + numbers.choice(["", "'", '"', "\\", "[", "}", ",", "\n", "0"]) + text[place + 1:]
    try:
        print(repr(text), tomllib.loads(text))
    except tomllib.TOMLDecodeError as error:
        print(repr(text), error, error.pos)
