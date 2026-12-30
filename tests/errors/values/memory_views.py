"""What a `memoryview` can't do."""

import io

buffer = bytearray(b"hello")
view = memoryview(buffer)
print(memoryview("text"), memoryview([1, 2]))
print(view + b"a", view < view, view.name, view == 3)
del view[0]
view[0] = "a"
view.format = "I"
buffer += view
buffer.extend(view)
buffer[0:2] = view
print(int.from_bytes(view), b"".join([view]), b"a" in view, view in b"abc")
io.BytesIO().write(view)
print(view)
match view:
    case [first, *_]:
        print(first)
match range(3):
    case [first, *_]:
        print(first)


def size(data: bytes) -> int:
    return len(data)


print(size(view))
