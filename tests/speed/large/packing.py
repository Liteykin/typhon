"""Packs data with LZ77 and Huffman codes into bits, and unpacks it again."""

import heapq
from collections import Counter

# A byte that stays as it is, or the length and the distance of a part that was there before.
type Token = int | tuple[int, int]

SHORTEST, LONGEST = 3, 66
WINDOW_BITS = 15
CANDIDATES = 12
END = 256 + LONGEST - SHORTEST + 1


class BitWriter:
    def __init__(self) -> None:
        self.data = bytearray()
        self.waiting = 0
        self.count = 0

    def write(self, value: int, width: int) -> None:
        self.waiting = self.waiting << width | value
        self.count += width
        while self.count >= 8:
            self.count -= 8
            self.data.append(self.waiting >> self.count)
            self.waiting &= (1 << self.count) - 1

    def finish(self) -> bytes:
        if self.count > 0:
            self.write(0, 8 - self.count)
        return bytes(self.data)


class BitReader:
    def __init__(self, data: bytes) -> None:
        self.data = data
        self.at = 0

    def bit(self) -> int:
        byte = self.data[self.at >> 3]
        bit = byte >> (7 - (self.at & 7)) & 1
        self.at += 1
        return bit

    def read(self, width: int) -> int:
        value = 0
        for _ in range(width):
            value = value << 1 | self.bit()
        return value


def common_length(data: bytes, first: int, second: int) -> int:
    limit = min(LONGEST, len(data) - second)
    length = 0
    while length < limit and data[first + length] == data[second + length]:
        length += 1
    return length


def find_repeats(data: bytes) -> list[Token]:
    tokens: list[Token] = []
    seen: dict[bytes, list[int]] = {}
    at = 0
    while at < len(data):
        length, distance = 1, 0
        for place in reversed(seen.get(data[at : at + SHORTEST], [])[-CANDIDATES:]):
            if at - place >= 1 << WINDOW_BITS:
                break
            common = common_length(data, place, at)
            if common > length:
                length, distance = common, at - place
        if length < SHORTEST:
            tokens.append(data[at])
            length = 1
        else:
            tokens.append((length, distance))
        for place in range(at, at + length):
            seen.setdefault(data[place : place + SHORTEST], []).append(place)
        at += length
    return tokens


def code_lengths(weights: Counter[int]) -> list[int]:
    """How many bits each symbol gets, by joining the two lightest trees until one is left."""
    heap = [(weight, symbol) for symbol, weight in weights.items()]
    heapq.heapify(heap)
    joined: list[tuple[int, int]] = []
    while len(heap) > 1:
        weight, left = heapq.heappop(heap)
        other, right = heapq.heappop(heap)
        heapq.heappush(heap, (weight + other, END + 1 + len(joined)))
        joined.append((left, right))
    depths = [0] * (END + 1 + len(joined))
    for i in reversed(range(len(joined))):
        for branch in joined[i]:
            depths[branch] = depths[END + 1 + i] + 1
    return depths[: END + 1]


def codes(lengths: list[int]) -> list[int]:
    """Counts up through the symbols from the shortest to the longest, so that the lengths are all one needs."""
    result = [0] * len(lengths)
    code = 0
    previous = 0
    for length, symbol in sorted([(length, symbol) for symbol, length in enumerate(lengths) if length > 0]):
        code <<= length - previous
        result[symbol] = code
        code += 1
        previous = length
    return result


def pack(data: bytes) -> bytes:
    tokens = find_repeats(data)
    symbols = [token if isinstance(token, int) else 256 + token[0] - SHORTEST for token in tokens]
    lengths = code_lengths(Counter([0, END, *symbols]))
    table = codes(lengths)
    writer = BitWriter()
    for length in lengths:
        writer.write(length, 5)
    for symbol, token in zip(symbols, tokens):
        writer.write(table[symbol], lengths[symbol])
        if not isinstance(token, int):
            writer.write(token[1], WINDOW_BITS)
    writer.write(table[END], lengths[END])
    return writer.finish()


def unpack(packed: bytes) -> bytes:
    reader = BitReader(packed)
    lengths = [reader.read(5) for _ in range(END + 1)]
    # Each node has two branches: another node if the number is positive, and a symbol if it is negative.
    nodes = [[0, 0]]
    for symbol, (code, length) in enumerate(zip(codes(lengths), lengths)):
        node = 0
        for i in range(length - 1, 0, -1):
            bit = code >> i & 1
            if nodes[node][bit] == 0:
                nodes[node][bit] = len(nodes)
                nodes.append([0, 0])
            node = nodes[node][bit]
        if length > 0:
            nodes[node][code & 1] = -symbol - 1
    data = bytearray()
    while True:
        node = 0
        while node >= 0:
            node = nodes[node][reader.bit()]
        symbol = -node - 1
        if symbol == END:
            return bytes(data)
        if symbol < 256:
            data.append(symbol)
            continue
        distance = reader.read(WINDOW_BITS)
        for _ in range(symbol - 256 + SHORTEST):
            data.append(data[-distance])


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def below(self, limit: int) -> int:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return (self.state >> 8) % limit


def story(random: Random, count: int) -> bytes:
    """Words that are made of syllables, where the first ones come up more often."""
    syllables = "ka to mi ren sol va du pe lin gor ash el".split()
    words = ["".join([syllables[random.below(12)] for _ in range(random.below(3) + 1)]) for _ in range(800)]
    text = [words[random.below(random.below(800) + 1)] for _ in range(count)]
    return " ".join(text).encode()


def main() -> None:
    random = Random(77)
    samples = {
        "story": story(random, 150_000),
        "table": "\n".join([f"{i},{i * i % 1000},{random.below(100)}" for i in range(50_000)]).encode(),
        "noise": bytes([random.below(256) for _ in range(100_000)]),
        "empty": b"",
        "zeros": bytes(200_000),
    }
    for name, data in samples.items():
        packed = pack(data)
        checksum = 0
        for byte in packed:
            checksum = (checksum * 31 + byte) % 1_000_000_007
        result = "same" if unpack(packed) == data else "different"
        print(f"{name}: {len(data)} -> {len(packed)} bytes, checksum {checksum}, {result} after unpacking")


main()
