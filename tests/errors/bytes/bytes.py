"""Bytes where a text is wanted, texts where bytes are, and changes of what can't be changed."""

import json


def size(data: bytes) -> int:
    return len(data)


def shout(text: str) -> str:
    return text.upper()


data = b"abc"
grown = bytearray(data)
print(bytes("x"))
data[0] = 1
grown += [1, 2]
print(size(grown))
print(size("text"))
print(shout(b"text"))
print(b"a" + "b")
print("a" + b"b")
print(b"abc" == "abc", b"abc" == [97, 98, 99])
data.append(1)
print(data.finds(b"a"))
print(bytes(["a"]))
print({grown: 1})
print(b"%d items" % 3)
print(json.dumps({"a": data}))
print("abc" in data)
print(data.split(","))
print(bytes(1.5))
print(b",".join(["a", "b"]))
print(",".join([b"a", b"b"]))
print(data.sort())
"x".decode()
x: bytes = "a"
y: bytearray = b"a"
z: list[int] = b"abc"
