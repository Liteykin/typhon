"""Class methods of built-in types that make an object of the class below."""

from collections import OrderedDict, Counter


class Cache(dict[str, int]):
    def total(self) -> int:
        return sum(self.values())


class Level(int):
    pass


class Temp(float):
    pass


class Order(OrderedDict[str, int]):
    pass


c = Cache.fromkeys(["a", "b"], 3)
print(c, type(c).__name__, c.total())
l = Level.from_bytes(b"\x01\x02", "big")
print(l, type(l).__name__)
t = Temp.fromhex("0x1.8p1")
print(t, type(t).__name__)
o = Order.fromkeys("ab", 1)
print(o, type(o).__name__)
print(Temp(0.5).as_integer_ratio(), Temp(2.0).is_integer(), Level(5).bit_length(), Temp(1.5).hex(), Level(5).to_bytes(2, "big"))


class Digest(bytes):
    pass


class Buffer(bytearray):
    def __init__(self, data: bytes) -> None:
        super().__init__(data)
        self.size = len(data)


print(Digest.fromhex("6162"), Buffer.fromhex("6162").size, type(Digest.fromhex("61")).__name__)


class Named(int):
    @classmethod
    def from_bytes(cls, data: bytes) -> "Named":
        return cls(len(data))


print(Named.from_bytes(b"abc"))
