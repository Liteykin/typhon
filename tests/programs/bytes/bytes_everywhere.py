"""Bytes as attributes, keys, items, members of unions, and in patterns."""
from collections.abc import Iterable, Iterator, Sequence
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Packet:
    kind: int
    body: bytes = b""

    def pack(self) -> bytes:
        return self.kind.to_bytes(1, "big") + len(self.body).to_bytes(2, "big") + self.body


@dataclass
class Buffer:
    data: bytearray = field(default_factory=bytearray)
    seen: dict[bytes, int] = field(default_factory=dict)

    def write(self, more: bytes) -> int:
        self.data += more
        self.seen[more] = self.seen.get(more, 0) + 1
        return len(more)


def unpack(data: bytes) -> Iterator[Packet]:
    place = 0
    while place < len(data):
        size = int.from_bytes(data[place + 1:place + 3], "big")
        yield Packet(data[place], data[place + 3:place + 3 + size])
        place += 3 + size


def checksum(values: Iterable[int]) -> int:
    total = 0
    for value in values:
        total = (total * 31 + value) % 65521
    return total


def middle(values: Sequence[int]) -> int:
    return values[len(values) // 2]


def name(value: bytes | str | int | None) -> str:
    match value:
        case None:
            return "nothing"
        case b"":
            return "no bytes"
        case b"GET" | b"PUT":
            return "a method"
        case bytes():
            return "bytes " + value.decode("utf-8", "replace")
        case str():
            return "text " + value
        case _:
            return f"number {value}"


def text_of(value: bytes | bytearray | str) -> str:
    if isinstance(value, bytearray):
        return value.decode()
    return value if isinstance(value, str) else value.decode()


def first(data: bytes | None = None) -> bytes:
    if data is None:
        return b"none"
    return data[:1] or b"empty"


def largest[T: (bytes, str)](items: list[T]) -> T:
    return max(items)


def rle(data: bytes) -> bytes:
    out = bytearray()
    place = 0
    while place < len(data):
        end = place
        while end < len(data) and data[end] == data[place] and end - place < 255:
            end += 1
        out += bytes([end - place, data[place]])
        place = end
    return bytes(out)


def crc(data: bytes) -> int:
    value = 0xFFFFFFFF
    for byte in data:
        value ^= byte
        for _ in range(8):
            value = value >> 1 ^ (0xEDB88320 if value & 1 else 0)
    return value ^ 0xFFFFFFFF


packets = [Packet(1, b"hi"), Packet(2), Packet(3, b"\x00\xff")]
wire = b"".join(packet.pack() for packet in packets)
print(wire, list(unpack(wire)) == packets)
for packet in unpack(wire):
    print(packet, hash(packet) == hash(Packet(packet.kind, packet.body)))
buffer = Buffer()
print(buffer.write(b"ab") + buffer.write(b"cd") + buffer.write(b"ab"), buffer)
print(checksum(b"hello"), checksum(bytearray(b"hello")), middle(b"abc"), checksum([1, 2]))
values: list[bytes | str | int | None] = [None, b"", b"GET", b"x\xff", "x", 3]
print([name(value) for value in values])
print(text_of(b"a"), text_of("b"), text_of(bytearray(b"c")), first(), first(b""), first(b"xyz"))
print(largest([b"a", b"c", b"b"]), largest(["x", "y"]), rle(b"aaabcc"), hex(crc(b"123456789")))
words = [b"pear", b"apple", b"fig"]
words.sort(key=len)
print(words, sorted(words), sorted(words, reverse=True), words.index(b"fig"), b"fig" in words, max(words, key=len))
print({b"a": 1} == {b"a": 1}, {b"x", b"x"}, (b"a", 1) < (b"b", 0), [bytearray(b"q")] == [bytearray(b"q")])
pairs = {word[:1]: word for word in words}
print(pairs, pairs.get(b"z"), pairs.pop(b"f"), dict(zip([b"k"], [b"v"])))
a, b, *rest = b"wxyz"
print(a, b, rest, [chr(byte) for byte in b"hey"], bytes(byte ^ 1 for byte in b"abc"), bytes(reversed(b"abc")))
print(isinstance(b"", bytes), type(b"").__name__, type(bytearray()) is bytearray, f"{b'a'!r:>8}|{len(b'abc'):03}")
matrix = [bytearray(3) for _ in range(2)]
matrix[0][1] = 7
matrix[1][2] |= 0x80
print(matrix, [list(row) for row in matrix])
view = b"".join([b"%d" [:1], b"x"])
print(view, b"abc" * 0, -1 * b"abc", bytes(b"abc"[i] for i in range(2)))
for i, (x, y) in enumerate(zip(b"abc", b"abd")):
    if x != y:
        print("differs at", i, x, y)


def grow(data: bytes, n: int) -> bytes:
    for _ in range(n):
        data += b"ab"
        data *= 1
    return data


kept = b"start"
other = kept
kept += b"more"
print(kept, other, len(grow(b"", 100000)))
joined = b""
for part in (b"a", b"b"):
    joined += part
print(joined)


class Log:
    def __init__(self) -> None:
        self.data = b""
        self.items: list[bytes] = [b"x"]

    def add(self, more: bytes) -> None:
        self.data += more
        self.items[0] += more


log = Log()
log.add(b"1")
log.add(b"2")
print(log.data, log.items)
array = bytearray(b"x")
same = array
array += b"yz"
print(same is array, same)


def many(*values: int) -> list[int]:
    return list(values)


print(many(*b"abc"), many(1, *bytearray(b"z")), [*b"ab", 3], (*b"q",), {*b"aa"})
