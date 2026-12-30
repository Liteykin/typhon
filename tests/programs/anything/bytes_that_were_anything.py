import sys
from typing import Any


def look(value: Any) -> str:
    if isinstance(value, bytes) and len(value) > 1:
        return f"{value[0]} {value[-1:]!r} {value[::-1]!r} {value + b'!'!r} {b'b' in value} {value < b'b'} {max(value)}"
    if isinstance(value, (bytes, bytearray)):
        return f"short {value!r} {len(value)}"
    if isinstance(value, int):
        return f"number {value + 1}"
    return "something else"


def total(values: list[Any]) -> int:
    found = 0
    for value in values:
        found += 1 if isinstance(value, str) else 0
    for value in values:
        if isinstance(value, bytes):
            found += value[0]
        elif isinstance(value, int):
            found += int(value)
    return found


values: list[Any] = [b"abc", bytearray(b"xy"), b"", 5, "text", sys.argv[0][:0].encode() + b"zz"]
for value in values:
    print(look(value))
print(total(values[:1] + values[3:]))
