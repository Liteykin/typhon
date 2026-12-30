"""Writing to the bytes behind a `memoryview` that can't be changed."""


def clear(view: memoryview) -> None:
    for place in range(len(view)):
        view[place] = 0


buffer = bytearray(b"abc")
clear(memoryview(buffer)[1:])
print(buffer)
clear(memoryview(b"abc"))
