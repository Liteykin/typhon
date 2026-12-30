"""`json.dumps` with its options, and `json.loads` into types with lists and dictionaries."""

import io
import json
from typing import NamedTuple

print(json.dumps({"a": 1, "b": [1.5, 2.0], }), json.dumps([1, 2, 3]), json.dumps("hé\n\"\\/\t\x7f\u2028😀"))
print(json.dumps({"b": [1, 2], "a": [], "c": [3]}, indent=2, sort_keys=True), json.dumps([[], [1]], indent="\t"))
every: list[bool | None | int | str | float | list[int] | dict[str, None | int]] = [
    True, None, 1, "x", 1.5, [1], {"a": None}
]
blank: dict[str, dict[str, int]] = {"a": {}}
print(json.dumps(every), json.dumps(blank, indent=1))
two: dict[str | None, int] = {None: 1, "a": 2}
print(json.dumps({1: "a", 2: "b"}), json.dumps({1.5: 1}), json.dumps({True: 1, False: 2}), json.dumps(two))
print(
    json.dumps((1, "a", (2.5, True))),
    json.dumps([float("nan"), float("inf"), -float("inf")]),
    json.dumps("é", ensure_ascii=False),
)
print(
    json.dumps([1, 2], separators=(",", ":")),
    json.dumps({"a": 1}, separators=(",", ":")),
    json.dumps(True),
    json.dumps(-5),
)
data: dict[str, list[int]] = json.loads('{"a": [1, 2], "b": [], "a": [3]}')
print(data)
mixed: dict[str, int | float | str | None | list[int | str] | dict[str, bool]] = json.loads(
    ' {"x": 1, "y": 1.5e3, "z": "\\u00e9\\ud83d\\ude00\\n", "n": null, "l": [1, "b"], "d": {"t": true, "f": false}} '
)
print(mixed)
for key, value in mixed.items():
    if isinstance(value, dict):
        print(key, value["t"])
    elif isinstance(value, list):
        print(key, len(value))
rows: list[list[float]] = json.loads("[[1.0, 2.5], [], [-0.0, 1e400, NaN, -Infinity]]")
print(rows)
number: int = json.loads(" 12 ")
text: str = json.loads('"abc"')
nothing: int | None = json.loads("null")
print(number, text, nothing)


def read(text: str) -> dict[str, dict[str, int | None]]:
    return json.loads(text)


print(read('{"a": {"b": 1, "c": null}}'))
for wrong in (
    "", "[", "[1", "[1,", "[1,]", "[1 2]", "{", '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a":1,}',
    "{a:1}", "[1] 2", '["a', '["\\x"]', '["\\u12"]', '["a\nb"]', "tru", "-", "01", "\ufeff[]",
    "[1,\n  2,\n x]",
):
    try:
        found: list[int | str] | dict[str, int] | int = json.loads(wrong)
        print("ok", found)
    except json.JSONDecodeError as error:
        print(error, error.pos, error.lineno, error.colno, error.msg, error.doc == wrong)
try:
    print(json.dumps([float("nan")], allow_nan=False))
except ValueError as error:
    print(error)
for wrong in (
    '"\\ud83d\\ude00"', '"\\ud83d\\u12"', '"\\u123', '"\\u1234', '"\\u12345"', '"\\', '"\\u',
    '"\\u12x4"', '"\\ud83d\\ude0"', '"\\ud83d\\ude0', '"\\ud83d\\ud', '"\\u+123"',
    '"\\ud83d\\ude00',
):
    try:
        letters: str = json.loads(wrong)
        print(letters)
    except json.JSONDecodeError as error:
        print(error)


class Row(NamedTuple):
    name: str
    size: int


file = io.StringIO()
json.dump({"row": Row("a", 1), "more": [], "none": None, "x": 1.5}, file, indent=4)
print(file.getvalue())
file.seek(0)
again: dict[str, list[str | int] | None | float] = json.load(file)
print(again)
print(json.dumps(None))
print(
    json.dumps([]),
    json.dumps({}),
    json.dumps([], indent=2),
    json.dumps([[], []]),
    json.dumps({"a": []}),
    json.dumps({"a": None}),
)
print(json.dumps([None, None]))
print(json.dumps(()))

# Bools take one byte each in a list, also the one behind which there is no more room.
rows: list[list[bool]] = [json.loads(json.dumps([True, False] * size)) for size in range(40)]
print(all(row == [True, False] * size for size, row in enumerate(rows)))
print(sum(len(row) for row in rows), rows[3], rows[39][-3:])
