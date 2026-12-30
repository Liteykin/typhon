"""An `__eq__` with a test for `bytes`, also where nothing in the program compares it with any."""


class Tag:
    def __init__(self, name: bytes) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Tag):
            return self.name == other.name
        if isinstance(other, bytes):
            return self.name == other or other.hex() == "00"
        if isinstance(other, bytearray):
            return list(self.name) == [number + 1 for number in other]
        return False


class Pair:
    def __init__(self, numbers: list[int]) -> None:
        self.numbers = numbers

    def __eq__(self, other: object) -> bool:
        if isinstance(other, (bytes, bytearray)):
            return self.numbers == list(other)
        return isinstance(other, Pair) and self.numbers == other.numbers


print(Tag(b"a") == Tag(b"a"), Tag(b"a") != Tag(b"b"))
print(Pair([1, 2]) == b"\x01\x02", Pair([1]) == bytearray(2), Pair([1]) == Pair([1]), b"\x01" == Pair([1]))
