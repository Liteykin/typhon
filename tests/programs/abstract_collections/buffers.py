"""`collections.abc.Buffer`: bytes, views, arrays and own classes with a `__buffer__`."""

from array import array
from collections.abc import Buffer
from typing import Any


class Packet:
    def __init__(self, data: bytes) -> None:
        self.data = data

    def __buffer__(self, flags: int, /) -> memoryview:
        return memoryview(self.data)


class Frame(Buffer):
    def __buffer__(self, flags: int, /) -> memoryview:
        return memoryview(b"frame")


def size(data: Buffer) -> int:
    return len(bytes(data))


def first(data: Buffer) -> int:
    with memoryview(data) as view:
        return view[0]


def total(parts: list[Buffer]) -> int:
    return sum(len(memoryview(part).tobytes()) for part in parts)


def ask(data: bytes | bytearray, flags: int) -> None:
    try:
        with data.__buffer__(flags) as view:
            print(view.readonly, len(view), view[0])
    except BufferError as error:
        print(error)


def main() -> None:
    print(size(b"abc"), size(bytearray(b"ab")), size(memoryview(b"a")), size(array("i", [1, 2])), size(Packet(b"hello")))
    print(first(b"abc"), first(bytearray(b"b")), first(Packet(b"hello")), first(Frame()))
    print(total([b"abc", bytearray(b"ab"), Packet(b"x")]))
    values: list[Any] = [b"a", bytearray(b"b"), "c", 3, [1], None, Packet(b"d"), memoryview(b"e"), array("b", [1])]
    print([isinstance(value, Buffer) for value in values], isinstance(Frame(), Buffer))
    for flags in (0, 1, 284):
        ask(b"ab", flags)
        ask(bytearray(b"ab"), flags)


main()
