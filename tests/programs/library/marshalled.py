"""`marshal`: values that go into bytes and come back, in all versions of the format."""
import io
import marshal
from typing import Any

print(marshal.version)
data = [0, 1, -1, 255, 2**31 - 1, 2**31, -(2**31), -(2**31) - 1, 2**60, -(10**40), 3**200]
for number in data:
    print(marshal.dumps(number, 2), marshal.loads(marshal.dumps(number)) == number)
values: dict[str, Any] = {
    "texts": ["", "abc", "é", "日本", "x" * 300, "abc"],
    "floats": (0.1, -2.5, 1e300, float("inf")),
    "flags": [True, False, None],
    "bytes": b"\x00\xff",
    "tuple": (1, (2, ()), ("three",)),
    "nested": {1: [2, {3: "four"}], (5, 6): b"seven"},
    "many": list(range(300)),
}
for version in range(marshal.version + 1):
    packed = marshal.dumps(values, version)
    print(version, marshal.loads(packed) == values)
    if version < 3:
        print(len(packed), packed[:200])
for value in ({1, 2, 3}, frozenset({"a"}), set[int](), bytearray(b"ab"), tuple(range(256))):
    print(marshal.dumps(value, 2)[:12])
some: set[int] = marshal.loads(marshal.dumps({1, 2, 3}))
letters: frozenset[str] = marshal.loads(marshal.dumps(frozenset({"a"}), 2))
long: tuple[int, ...] = marshal.loads(marshal.dumps(tuple(range(256))))
print(some, letters, len(long), sum(long), marshal.loads(marshal.dumps(bytearray(b"ab"))))
print(marshal.dumps(1.5, 1), marshal.dumps(0.1, 0), marshal.dumps(1 + 2j, 2), marshal.dumps(1 - 0.5j, 1))
print(marshal.dumps(..., 2))
print(marshal.dumps(memoryview(b"view"), 2))

# The same object comes back as the same one, from version 3 on.
row, group = [1], {2}
for version in (2, 3, 4, 6):
    rows: list[list[int]] = marshal.loads(marshal.dumps([row, row, [1]], version))
    groups: list[set[int]] = marshal.loads(marshal.dumps([group, group, {2}], version))
    print(rows, rows[0] is rows[1], rows[0] is rows[2], groups[0] is groups[1], groups[0] is groups[2])
around: list[Any] = [1]
around.append(around)
back = marshal.loads(marshal.dumps(around))
print(back[1] is back, back)
try:
    marshal.dumps(around, 2)
except ValueError as error:
    print(error)

# Types of the program for what is read.
counts: dict[str, tuple[int, float]] = marshal.loads(marshal.dumps({"a": (1, 2.5)}))
for name, (count, size) in counts.items():
    print(name.upper(), count + 1, size * 2)

# One after the other in a file.
file = io.BytesIO()
for step in range(3):
    marshal.dump(["step", step, "x" * 70_000 * step], file)
marshal.dump(None, file, 0)
file.seek(0)
for _ in range(3):
    found = marshal.load(file)
    print(found[0], found[1], len(found[2]), file.tell() > 0)
print(marshal.load(file))
try:
    marshal.load(file)
except EOFError as error:
    print(error)
print(marshal.loads(bytearray(b"i\x05\x00\x00\x00 and more")), marshal.loads(b"N", allow_code=False))
