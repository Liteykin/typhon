"""`json.JSONDecoder`, and what the hooks of `json.loads` do."""

import io
import json
import sys
from collections import OrderedDict
from dataclasses import dataclass
from decimal import Decimal
from types import SimpleNamespace
from typing import Any


@dataclass
class Point:
    x: int
    y: int


def as_point(d: dict[str, Any]) -> Any:
    if "x" in d and "y" in d:
        return Point(d["x"], d["y"])
    return d


class Decoder(json.JSONDecoder):
    def __init__(self) -> None:
        super().__init__(object_hook=self.made)

    def made(self, d: dict[str, Any]) -> Any:
        return as_point(d)


text = '{"a": [1, 2.50, {"x": 1, "y": 2}], "b": null, "c": [true, false, "\\u00e9\\n"], "a2": {}, "n": [[], [[]]]}'
print(json.loads(text, object_hook=as_point))
print(json.loads(text, object_pairs_hook=lambda pairs: pairs))
print(json.loads(text, parse_float=Decimal, parse_int=float))
print(json.loads(text, object_hook=lambda d: SimpleNamespace(**d)).a[2].y)
print(json.loads(text, array_hook=tuple))
print(json.loads('[NaN, -Infinity, Infinity, 1]', parse_constant=lambda name: name + "!"))
print(json.loads('[NaN, -Infinity, Infinity, 1e400]', parse_int=str))
print(json.loads(text, cls=Decoder), json.loads("  [1] ", cls=json.JSONDecoder))
print(json.loads(b'{"a": 1}'), json.loads(bytearray(b"[1]")), json.loads("[1]".encode("utf-16")))
print(json.loads("[1]".encode("utf-8-sig"), parse_int=str), json.loads("[1]".encode("utf-32-le")))
print(json.detect_encoding(b"ab"), json.detect_encoding(b"a\0b\0"))
decoder = json.JSONDecoder()
print(decoder.decode(' {"k": "v"} '), decoder.raw_decode("[1, 2] rest"), decoder.raw_decode("x 12 y", 2))
position = 0
found: list[Any] = []
stream = '{"a": 1}{"b": 2}[3]é"4"'
while position < len(stream):
    if stream[position] == "é":
        position += 1
    value, position = decoder.raw_decode(stream, position)
    found.append(value)
print(found)
loose = json.JSONDecoder(strict=False)
print(loose.decode('"a\tb\nc"') == "a\tb\nc", loose.strict, decoder.strict)
for bad in ("", " ", "[1,]", "[1 2]", '{"a" 1}', '{"a": 1,}', "{1: 2}", '{"a": 1, 2}', "[1] 2", '"a\tb"', '"abc', '"\\x"',
            '"\\u12"', "nul", "-", "[", "{", '{"a":', "\ufeff1", "[1, tru]", '["é", x]'):
    for hook in (None, as_point):
        try:
            print(json.loads(bad) if hook is None else json.loads(bad, object_hook=hook))
        except json.JSONDecodeError as e:
            print(repr(bad), e, e.pos, e.lineno, e.colno)
for index in (-1, 5, 100):
    try:
        print(decoder.raw_decode("[1] ", index))
    except ValueError as e:
        print(type(e).__name__, e)
print(json.load(io.StringIO('{"x": 5, "y": 6}'), object_hook=as_point))
data: dict[str, Any] = json.loads('{"d": {"e": 1}}', object_hook=as_point)
print(data["d"]["e"])


def noisy(d: dict[str, Any]) -> Any:
    print("made", d)
    return d


try:
    json.loads('[{"a": 1}, {"b": {"c": 2}}, x]', object_hook=noisy)
except ValueError as e:
    print(e)
