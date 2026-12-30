"""`json.loads` of random texts, most of them right and some of them damaged."""

import json

type Zero = int | float | str | bool | None
type One = Zero | list[Zero] | dict[str, Zero]
type Two = Zero | list[One] | dict[str, One]
type Three = Zero | list[Two] | dict[str, Two]

seed = 99


def rand(n: int) -> int:
    global seed
    seed = (seed * 1103515245 + 12345) % 2147483648
    return (seed >> 8) % n


PIECES = [
    "1", "-0", "0", "12.5", "1e5", "-1.5E-7", "1.", "01", "-", "1e", "true", "false", "null", "nul",
    "NaN", "Infinity", "-Infinity", '"a"', '"\\n\\u00e9"', '"\\u00e8"', '"\\x"', '"\\u12"', '"é😀"',
    '"', '""', '"\\"', '"a\tb"', "123456789012345678", '"\\/\\b"', "\\", "x",
]
SPACES = ["", "", "", "", " ", "\n", "\t ", "\r\n"]


def space() -> str:
    return SPACES[rand(len(SPACES))]


def make(depth: int) -> str:
    kind = rand(3) if depth > 0 else 0
    if kind == 0:
        return PIECES[
            rand(len(PIECES))
            if rand(12) == 0
            else [0, 1, 2, 3, 4, 5, 10, 11, 12, 14, 17, 18, 19, 22, 24, 27, 28][rand(17)]
        ]
    items: list[str] = []
    for _ in range(rand(4)):
        item = space() + make(depth - 1) + space()
        if kind == 1:
            item = space() + ['"a"', '"b"', '"\\u0061"', '"é"', '"x y"', "1"][
                rand(5 + (rand(20) == 0))
            ] + space() + ":" + item
        items.append(item)
    if not items:
        items.append(space())
    text = ",".join(items)
    return "{" + text + "}" if kind == 1 else "[" + text + "]"


def broken(text: str) -> str:
    at = rand(len(text) + 1)
    kind = rand(4)
    if kind == 0:
        return text[:at]
    if kind == 1:
        return text[:at] + text[at + 1:]
    if kind == 2:
        return text[:at] + '{}[],:"\\ 1ue'[rand(12)] + text[at:]
    return text


good = 0
for i in range(3000):
    text = make(2)
    if rand(2) == 0:
        text = broken(text)
    try:
        value: Three = json.loads(space() + text + space())
        good += 1
        print(json.dumps(value))
        if i % 3 == 0:
            print(json.dumps(value, indent=rand(3), sort_keys=True, ensure_ascii=False), repr(value))
    except json.JSONDecodeError as error:
        print(error)
print(good)
