# Data in the formats `zlib`, `gzip` and `deflate`. What `compress` finds and in which order it
# looks is what the C library does, so the results are the same to the byte.
import binascii
from typing import final

def RefuseLater(allowed: bool, text: str) -> None: ...
def SysPlatform() -> str: ...

# The version of the C library that this follows.
ZLIB_VERSION = "1.2.12"
ZLIB_RUNTIME_VERSION = "1.2.12"
DEFLATED = 8
DEF_BUF_SIZE = 16384
DEF_MEM_LEVEL = 8
MAX_WBITS = 15
Z_NO_COMPRESSION = 0
Z_BEST_SPEED = 1
Z_BEST_COMPRESSION = 9
Z_DEFAULT_COMPRESSION = -1
Z_DEFAULT_STRATEGY = 0
Z_FILTERED = 1
Z_HUFFMAN_ONLY = 2
Z_RLE = 3
Z_FIXED = 4
Z_NO_FLUSH = 0
Z_PARTIAL_FLUSH = 1
Z_SYNC_FLUSH = 2
Z_FULL_FLUSH = 3
Z_FINISH = 4
Z_BLOCK = 5
Z_TREES = 6

class error(Exception):
    __module__ = "zlib"

def crc32(data: bytes | bytearray, value: int = 0, /) -> int:
    return binascii.crc32(data, value)

# The checksum of two pieces, by the checksums of both and the size of the second one.
def crc32_combine(crc1: int, crc2: int, len2: int, /) -> int:
    _check_size(len2)
    # The first one moves on by 8 bits for each byte, as a product of polynomials.
    step, power = 0x00800000, 0x80000000
    while len2:
        if len2 & 1:
            power = _product(step, power)
        step = _product(step, step)
        len2 >>= 1
    return _product(power, crc1 & 0xFFFFFFFF) ^ (crc2 & 0xFFFFFFFF)

def _check_size(size: int) -> None:
    if size < 0:
        raise ValueError("len2 must be non-negative")
    if size > 9223372036854775807:
        raise OverflowError("Python int too large to convert to C ssize_t")

# The product of two polynomials modulo the one of the checksum, with the highest power in the lowest bit.
def _product(first: int, second: int) -> int:
    found = 0
    for bit in range(31, -1, -1):
        if first >> bit & 1:
            found ^= second
        second = second >> 1 ^ (0xEDB88320 if second & 1 else 0)
    return found

def adler32_combine(adler1: int, adler2: int, len2: int, /) -> int:
    _check_size(len2)
    adler1, adler2, rest = adler1 & 0xFFFFFFFF, adler2 & 0xFFFFFFFF, len2 % 65521
    low = adler1 & 0xFFFF
    high = rest * low % 65521 + (adler1 >> 16) + (adler2 >> 16) + 65521 - rest
    low += (adler2 & 0xFFFF) + 65520
    for _ in range(2):
        if low >= 65521:
            low -= 65521
    if high >= 131042:
        high -= 131042
    if high >= 65521:
        high -= 65521
    return low | high << 16

def adler32(data: bytes | bytearray, value: int = 1, /) -> int:
    low, high = (value & 0xFFFF) % 65521, (value >> 16 & 0xFFFF) % 65521
    all = bytes(data)
    for start in range(0, len(all), 4096):
        for at in range(start, min(start + 4096, len(all))):
            low += all[at]
            high += low
        low %= 65521
        high %= 65521
    return high << 16 | low

# The lengths from 3 to 258 and the distances up to 32768 have codes for groups of them, with
# bits that say which one of a group it is.
_LENGTHS: list[int] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258
]
_LENGTH_BITS: list[int] = [0] * 8 + [1] * 4 + [2] * 4 + [3] * 4 + [4] * 4 + [5] * 4 + [0]
_DISTANCES: list[int] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577
]
_DISTANCE_BITS: list[int] = [max(code // 2 - 1, 0) for code in range(30)]
_ORDER: list[int] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]
_FIXED: list[int] = [8] * 144 + [9] * 112 + [7] * 24 + [8] * 8

def _groups(starts: list[int], bits: list[int], size: int) -> list[int]:
    codes = [0] * (size + 1)
    for code, start in enumerate(starts):
        for value in range(start, min(start + (1 << bits[code]), size + 1)):
            codes[value] = code
    return codes

_CODE_OF_LENGTH: list[int] = _groups(_LENGTHS, _LENGTH_BITS, 258)
_CODE_OF_DISTANCE: list[int] = _groups(_DISTANCES, _DISTANCE_BITS, 32768)

# The bits of a code come in the opposite order.
def _reversed_bits(code: int, size: int) -> int:
    result = 0
    for _ in range(size):
        result = result << 1 | code & 1
        code >>= 1
    return result

def _codes_for(sizes: list[int]) -> list[int]:
    count = [0] * 17
    for size in sizes:
        count[size] += 1
    count[0] = 0
    following = [0] * 17
    code = 0
    for size in range(1, 16):
        code = code + count[size - 1] << 1
        following[size] = code
    result = [0] * len(sizes)
    for symbol, size in enumerate(sizes):
        if size != 0:
            result[symbol] = _reversed_bits(following[size], size)
            following[size] += 1
    return result

_FIXED_CODES: list[int] = _codes_for(_FIXED)
_FIXED_DISTANCES: list[int] = [_reversed_bits(code, 5) for code in range(30)]

# For each level: how long a match has to be to look less for a better one, to not look for one
# at the next byte, and to stop; and how many places to look at.
_SYSTEM: int = 19 if SysPlatform() == "darwin" else 3
_LEVELS: tuple[tuple[int, int, int, int], ...] = (
    (0, 0, 0, 0), (4, 4, 8, 4), (4, 5, 16, 8), (4, 6, 32, 32), (4, 4, 16, 16),
    (8, 16, 32, 32), (8, 16, 128, 128), (8, 32, 128, 256), (32, 128, 258, 1024), (32, 258, 258, 4096)
)  # fmt: skip

# Counts symbols, and finds the shortest codes for them.
@final
class _Tree:
    def __init__(self, count: int, fixed: list[int], extra: list[int], base: int, longest: int) -> None:
        self.count = count
        self.fixed = fixed
        self.extra = extra
        self.base = base
        self.longest = longest
        self.uses = [0] * (2 * count + 1)
        self.sizes = [0] * (2 * count + 1)
        self.codes: list[int] = []
        self.last = 0
        self.cost = 0
        self.fixed_cost = 0

    def clear(self) -> None:
        for symbol in range(self.count):
            self.uses[symbol] = 0

    def copy(self) -> _Tree:
        new = _Tree(self.count, self.fixed, self.extra, self.base, self.longest)
        new.uses = self.uses.copy()
        return new

    def build(self) -> None:
        uses, sizes, count = self.uses, self.sizes, self.count
        heap = [0]
        self.last = -1
        self.cost = 0
        self.fixed_cost = 0
        depth = [0] * (2 * count + 1)
        for symbol in range(count):
            sizes[symbol] = 0
            if uses[symbol] != 0:
                heap.append(symbol)
                self.last = symbol
        # At least two, so that no code is empty.
        while len(heap) < 3:
            symbol = 0
            if self.last < 2:
                self.last += 1
                symbol = self.last
            heap.append(symbol)
            uses[symbol] = 1
            self.cost -= 1
            if self.fixed:
                self.fixed_cost -= self.fixed[symbol]
        for at in range((len(heap) - 1) // 2, 0, -1):
            _sift(heap, at, uses, depth)
        parents = [0] * (2 * count + 1)
        order: list[int] = []
        node = count
        while len(heap) > 2:
            one = heap[1]
            last = heap.pop()
            heap[1] = last
            _sift(heap, 1, uses, depth)
            other = heap[1]
            order.append(one)
            order.append(other)
            uses[node] = uses[one] + uses[other]
            depth[node] = max(depth[one], depth[other]) + 1
            parents[one] = node
            parents[other] = node
            heap[1] = node
            node += 1
            _sift(heap, 1, uses, depth)
        order.append(heap[1])
        order.reverse()
        self._find_sizes(order, parents)
        self.codes = _codes_for(sizes[:count])

    def _find_sizes(self, order: list[int], parents: list[int]) -> None:
        uses, sizes = self.uses, self.sizes
        found = [0] * 17
        too_long = 0
        sizes[order[0]] = 0
        for node in order[1:]:
            size = sizes[parents[node]] + 1
            if size > self.longest:
                size = self.longest
                too_long += 1
            sizes[node] = size
            if node >= self.count:
                continue
            found[size] += 1
            extra = self.extra[node - self.base] if node >= self.base else 0
            self.cost += uses[node] * (size + extra)
            if self.fixed:
                self.fixed_cost += uses[node] * (self.fixed[node] + extra)
        if too_long == 0:
            return
        while too_long > 0:
            size = self.longest - 1
            while found[size] == 0:
                size -= 1
            found[size] -= 1
            found[size + 1] += 2
            found[self.longest] -= 1
            too_long -= 2
        at = len(order)
        for size in range(self.longest, 0, -1):
            left = found[size]
            while left != 0:
                at -= 1
                node = order[at]
                if node >= self.count:
                    continue
                if sizes[node] != size:
                    self.cost += (size - sizes[node]) * uses[node]
                    sizes[node] = size
                left -= 1

def _sift(heap: list[int], at: int, uses: list[int], depth: list[int]) -> None:
    moved = heap[at]
    count = uses[moved]
    below = 2 * at
    while below < len(heap):
        if below + 1 < len(heap):
            one, other = heap[below + 1], heap[below]
            if uses[one] < uses[other] or uses[one] == uses[other] and depth[one] <= depth[other]:
                below += 1
        child = heap[below]
        if count < uses[child] or count == uses[child] and depth[moved] <= depth[child]:
            break
        heap[at] = child
        at = below
        below *= 2
    heap[at] = moved

@final
class Compress:
    __module__ = "zlib"

    def __init__(self, _level: int, _window: int, _memory: int, _strategy: int, _wrap: int) -> None:
        self._level = _level
        self._strategy = _strategy
        # 0 is for nothing around the data, 1 for `zlib` and 2 for `gzip`.
        self._wrap = _wrap
        self._bits = _window
        self._size = 1 << _window
        self._window = bytearray(2 * self._size + 300)
        self._before = [0] * self._size
        self._hash_mask = (1 << _memory + 7) - 1
        self._shift = (_memory + 9) // 3
        self._last = [0] * (self._hash_mask + 1)
        self._most = (1 << _memory + 6) - 1
        self._hash = 0
        self._start = 0
        self._ahead = 0
        self._block = 0
        self._to_insert = 0
        self._length = 2
        self._previous = 2
        self._match = 0
        self._has_one = False
        self._symbols: list[int] = []
        self._letters = _Tree(286, _FIXED, _LENGTH_BITS, 257, 15)
        self._distances = _Tree(30, [5] * 30, _DISTANCE_BITS, 0, 15)
        self._letters.uses[256] = 1
        self._out = bytearray()
        self._hold = 0
        self._held = 0
        self._input = b""
        self._at = 0
        self._flushed = -2
        self._is_done = False
        self._has_header = False
        self._sum = 0 if _wrap == 2 else 1
        self._total = 0
        self._dictionary = 0
        self._has_dictionary = False
        self._note = "inconsistent stream state"

    def compress(self, data: bytes | bytearray, /) -> bytes:
        if self._is_done:
            raise error(f"Error -2 while compressing data: {self._note}")
        self._input = bytes(data)
        self._at = 0
        self._run(0)
        return self._take()

    def flush(self, mode: int = 4, /) -> bytes:
        if mode == 0:
            return b""
        if self._is_done or not 0 <= mode <= 5:
            raise error(f"Error -2 while flushing: {self._note}")
        self._input = b""
        self._at = 0
        self._run(mode)
        return self._take()

    def copy(self) -> Compress:
        if self._is_done:
            raise ValueError("Inconsistent stream state")
        new = Compress(self._level, self._bits, 1, self._strategy, self._wrap)
        new._window = self._window.copy()
        new._before = self._before.copy()
        new._hash_mask = self._hash_mask
        new._shift = self._shift
        new._last = self._last.copy()
        new._most = self._most
        new._hash = self._hash
        new._start = self._start
        new._ahead = self._ahead
        new._block = self._block
        new._to_insert = self._to_insert
        new._length = self._length
        new._previous = self._previous
        new._match = self._match
        new._has_one = self._has_one
        new._symbols = self._symbols.copy()
        new._letters = self._letters.copy()
        new._distances = self._distances.copy()
        new._hold = self._hold
        new._held = self._held
        new._flushed = self._flushed
        new._has_header = self._has_header
        new._sum = self._sum
        new._total = self._total
        new._dictionary = self._dictionary
        new._has_dictionary = self._has_dictionary
        new._note = self._note
        return new

    def _take(self) -> bytes:
        done = bytes(self._out)
        self._out = bytearray()
        return done

    def _set_dictionary(self, data: bytes) -> None:
        self._has_dictionary = True
        if self._wrap == 1:
            self._dictionary = adler32(data)
        self._input = data[-self._size:]
        self._at = 0
        self._fill()
        while self._ahead >= 3:
            for at in range(self._start, self._start + self._ahead - 2):
                self._insert(at)
            self._start += self._ahead - 2
            self._ahead = 2
            self._fill()
        self._start += self._ahead
        self._block = self._start
        self._to_insert = self._ahead
        self._ahead = 0

    def _run(self, flush: int) -> None:
        if not self._has_header:
            self._has_header = True
            self._header()
        before = self._flushed
        self._flushed = flush
        has_input = len(self._input) > 0
        if not has_input and flush != 4 and _rank(flush) <= _rank(before):
            self._note = "buffer error"
            return
        if has_input or self._ahead != 0 or flush != 0:
            if self._strategy == 2:
                is_done = self._only_letters(flush)
            elif self._strategy == 3:
                is_done = self._runs(flush)
            elif self._level <= 3:
                is_done = self._fast(flush)
            else:
                is_done = self._slow(flush)
            if not is_done:
                return
            if flush == 4:
                self._end_block(True)
            else:
                if self._symbols:
                    self._end_block(False)
                if flush == 1:
                    self._write(2, 3)
                    self._write(0, 7)
                elif flush != 5:
                    self._stored(0, 0, False)
                    if flush == 3:
                        for at in range(len(self._last)):
                            self._last[at] = 0
                        if self._ahead == 0:
                            self._start = 0
                            self._block = 0
                            self._to_insert = 0
        if flush == 4:
            self._is_done = True
            if self._wrap == 1:
                self._out.extend(self._sum.to_bytes(4, "big"))
            elif self._wrap == 2:
                self._out.extend(self._sum.to_bytes(4, "little"))
                self._out.extend((self._total & 0xFFFFFFFF).to_bytes(4, "little"))

    def _header(self) -> None:
        is_quick = self._strategy >= 2 or self._level < 2
        if self._wrap == 1:
            kind = 0 if is_quick else 1 if self._level < 6 else 2 if self._level == 6 else 3
            header = (8 + (self._bits - 8 << 4) << 8) | kind << 6
            if self._has_dictionary:
                header |= 32
            header += 31 - header % 31
            self._out.extend(header.to_bytes(2, "big"))
            if self._has_dictionary:
                self._out.extend(self._dictionary.to_bytes(4, "big"))
        elif self._wrap == 2:
            self._out.extend(b"\x1f\x8b\x08\0\0\0\0\0")
            self._out.append(2 if self._level == 9 else 4 if is_quick else 0)
            self._out.append(_SYSTEM)

    # Moves what is there to the start if there is no room, and reads more.
    def _fill(self) -> None:
        window, size = self._window, self._size
        while True:
            room = 2 * size - self._ahead - self._start
            if self._start >= 2 * size - 262:
                window[:size] = window[size:2 * size]
                self._match -= size
                self._start -= size
                self._block -= size
                self._to_insert = min(self._to_insert, self._start)
                last, before = self._last, self._before
                for at in range(len(last)):
                    last[at] = max(last[at] - size, 0)
                for at in range(size):
                    before[at] = max(before[at] - size, 0)
                room += size
            count = min(len(self._input) - self._at, room)
            if count == 0:
                return
            taken = self._input[self._at:self._at + count]
            if self._wrap == 1 and self._has_header:
                self._sum = adler32(taken, self._sum)
            elif self._wrap == 2:
                self._sum = binascii.crc32(taken, self._sum)
            self._total += count
            to = self._start + self._ahead
            window[to:to + count] = taken
            self._at += count
            self._ahead += count
            if self._ahead + self._to_insert >= 3:
                at = self._start - self._to_insert
                self._hash = (window[at] << self._shift ^ window[at + 1]) & self._hash_mask
                while self._to_insert != 0:
                    self._insert(at)
                    at += 1
                    self._to_insert -= 1
                    if self._ahead + self._to_insert < 3:
                        break
            if self._ahead >= 262 or self._at == len(self._input):
                return

    # Notes that three bytes are at this place. Returns where the same hash was before.
    def _insert(self, at: int) -> int:
        self._hash = (self._hash << self._shift ^ self._window[at + 2]) & self._hash_mask
        before = self._last[self._hash]
        self._before[at & self._size - 1] = before
        self._last[self._hash] = at
        return before

    def _longest(self, at: int) -> int:
        good, _, nice, looks = _LEVELS[self._level]
        window, before, mask = self._window, self._before, self._size - 1
        start, best = self._start, self._previous
        lowest = max(start - self._size + 262, 0)
        if best >= good:
            looks >>= 2
        nice = min(nice, self._ahead)
        while True:
            if (
                window[at + best] == window[start + best]
                and window[at + best - 1] == window[start + best - 1]
                and window[at] == window[start]
                and window[at + 1] == window[start + 1]
            ):
                length = 2
                while length < 258 and window[at + length] == window[start + length]:
                    length += 1
                if length > best:
                    self._match = at
                    best = length
                    if length >= nice:
                        break
            at = before[at & mask]
            looks -= 1
            if at <= lowest or looks == 0:
                break
        return min(best, self._ahead)

    # Notes a byte, or a match if there is a distance. Returns whether the block is full.
    def _add(self, distance: int, value: int) -> bool:
        self._symbols.append(distance << 16 | value)
        if distance == 0:
            self._letters.uses[value] += 1
        else:
            self._letters.uses[_CODE_OF_LENGTH[value] + 257] += 1
            self._distances.uses[_CODE_OF_DISTANCE[distance]] += 1
        return len(self._symbols) == self._most

    def _has_enough(self, wanted: int) -> bool:
        if self._ahead < wanted:
            self._fill()
        return self._ahead >= wanted

    def _fast(self, flush: int) -> bool:
        window, most = self._window, _LEVELS[self._level][1]
        while True:
            if not self._has_enough(262):
                if flush == 0:
                    return False
                if self._ahead == 0:
                    break
            found = self._insert(self._start) if self._ahead >= 3 else 0
            length = 0
            if found != 0 and self._start - found <= self._size - 262:
                length = self._longest(found)
            if length >= 3:
                is_full = self._add(self._start - self._match, length)
                self._ahead -= length
                if length <= most and self._ahead >= 3:
                    for _ in range(length - 1):
                        self._start += 1
                        self._insert(self._start)
                    self._start += 1
                else:
                    self._start += length
                    self._hash = (window[self._start] << self._shift ^ window[self._start + 1]) & self._hash_mask
            else:
                is_full = self._add(0, window[self._start])
                self._ahead -= 1
                self._start += 1
            if is_full:
                self._end_block(False)
        self._to_insert = min(self._start, 2)
        return True

    # Looks for a longer match at the next byte before it takes one.
    def _slow(self, flush: int) -> bool:
        window, most = self._window, _LEVELS[self._level][1]
        while True:
            if not self._has_enough(262):
                if flush == 0:
                    return False
                if self._ahead == 0:
                    break
            found = self._insert(self._start) if self._ahead >= 3 else 0
            self._previous = self._length
            earlier = self._match
            self._length = 2
            if found != 0 and self._previous < most and self._start - found <= self._size - 262:
                self._length = self._longest(found)
                is_far = self._length == 3 and self._start - self._match > 4096
                if self._length <= 5 and (self._strategy == 1 or is_far):
                    self._length = 2
            if self._previous >= 3 and self._length <= self._previous:
                last = self._start + self._ahead - 3
                is_full = self._add(self._start - 1 - earlier, self._previous)
                self._ahead -= self._previous - 1
                for _ in range(self._previous - 2):
                    self._start += 1
                    if self._start <= last:
                        self._insert(self._start)
                self._has_one = False
                self._length = 2
                self._start += 1
                if is_full:
                    self._end_block(False)
            else:
                if self._has_one and self._add(0, window[self._start - 1]):
                    self._end_block(False)
                self._has_one = True
                self._start += 1
                self._ahead -= 1
        if self._has_one:
            self._add(0, window[self._start - 1])
            self._has_one = False
        self._to_insert = min(self._start, 2)
        return True

    # Only finds the same byte many times in a row.
    def _runs(self, flush: int) -> bool:
        window = self._window
        while True:
            if not self._has_enough(259):
                if flush == 0:
                    return False
                if self._ahead == 0:
                    break
            start, length = self._start, 0
            if self._ahead >= 3 and start > 0:
                before = window[start - 1]
                while length < 258 and window[start + length] == before:
                    length += 1
                length = min(length, self._ahead) if length >= 3 else 0
            if length >= 3:
                is_full = self._add(1, length)
            else:
                length = 1
                is_full = self._add(0, window[start])
            self._ahead -= length
            self._start += length
            if is_full:
                self._end_block(False)
        self._to_insert = 0
        return True

    def _only_letters(self, flush: int) -> bool:
        while self._has_enough(1):
            is_full = self._add(0, self._window[self._start])
            self._ahead -= 1
            self._start += 1
            if is_full:
                self._end_block(False)
        self._to_insert = 0
        return flush != 0

    def _write(self, value: int, bits: int) -> None:
        self._hold |= value << self._held
        self._held += bits
        while self._held >= 8:
            self._out.append(self._hold & 255)
            self._hold >>= 8
            self._held -= 8

    def _to_bytes(self) -> None:
        if self._held > 0:
            self._out.append(self._hold & 255)
        self._hold = 0
        self._held = 0

    def _stored(self, start: int, size: int, is_last: bool) -> None:
        self._write(int(is_last), 3)
        self._to_bytes()
        self._out.extend(size.to_bytes(2, "little"))
        self._out.extend((size ^ 0xFFFF).to_bytes(2, "little"))
        self._out.extend(self._window[start:start + size])

    def _end_block(self, is_last: bool) -> None:
        size = self._start - self._block
        letters, distances = self._letters, self._distances
        letters.build()
        distances.build()
        runs = _run_lengths(letters.sizes[:letters.last + 1]) + _run_lengths(distances.sizes[:distances.last + 1])
        lengths = _Tree(19, [], [2, 3, 7], 16, 7)
        for run in runs:
            lengths.uses[run & 31] += 1
        lengths.build()
        count = 19
        while count > 3 and lengths.sizes[_ORDER[count - 1]] == 0:
            count -= 1
        cost = letters.cost + distances.cost + lengths.cost + 3 * count + 14
        fixed_size = letters.fixed_cost + distances.fixed_cost + 10 >> 3
        best = min(cost + 10 >> 3, fixed_size)
        if size + 4 <= best and self._block >= 0:
            self._stored(self._block, size, is_last)
        elif self._strategy == 4 or fixed_size == best:
            self._write(2 + int(is_last), 3)
            self._write_symbols(_FIXED_CODES, _FIXED, _FIXED_DISTANCES, distances.fixed)
        else:
            self._write(4 + int(is_last), 3)
            self._write(letters.last - 256, 5)
            self._write(distances.last, 5)
            self._write(count - 4, 4)
            for at in range(count):
                self._write(lengths.sizes[_ORDER[at]], 3)
            for run in runs:
                symbol = run & 31
                self._write(lengths.codes[symbol], lengths.sizes[symbol])
                if symbol >= 16:
                    self._write(run >> 5, 2 if symbol == 16 else 3 if symbol == 17 else 7)
            self._write_symbols(letters.codes, letters.sizes, distances.codes, distances.sizes)
        if is_last:
            self._to_bytes()
        letters.clear()
        distances.clear()
        letters.uses[256] = 1
        self._symbols.clear()
        self._block = self._start

    def _write_symbols(
        self, codes: list[int], sizes: list[int], distance_codes: list[int], distance_sizes: list[int]
    ) -> None:
        out, hold, held = self._out, self._hold, self._held
        for symbol in self._symbols:
            distance, value = symbol >> 16, symbol & 0xFFFF
            if distance == 0:
                hold |= codes[value] << held
                held += sizes[value]
            else:
                code = _CODE_OF_LENGTH[value]
                hold |= codes[code + 257] << held
                held += sizes[code + 257]
                hold |= value - _LENGTHS[code] << held
                held += _LENGTH_BITS[code]
                code = _CODE_OF_DISTANCE[distance]
                hold |= distance_codes[code] << held
                held += distance_sizes[code]
                hold |= distance - _DISTANCES[code] << held
                held += _DISTANCE_BITS[code]
            while held >= 8:
                out.append(hold & 255)
                hold >>= 8
                held -= 8
        self._hold = hold
        self._held = held
        self._write(codes[256], sizes[256])

def _rank(flush: int) -> int:
    return flush * 2 - (9 if flush > 4 else 0)

# The sizes of codes as symbols: a size, or one of three ways to repeat what comes with a count.
def _run_lengths(sizes: list[int]) -> list[int]:
    result: list[int] = []
    at, before = 0, -1
    while at < len(sizes):
        size = sizes[at]
        end = at + 1
        most = 138 if size == 0 else 6 if size == before else 7
        while end < len(sizes) and end - at < most and sizes[end] == size:
            end += 1
        count = end - at
        if size != 0 and size != before:
            result.append(size)
            count -= 1
        if size == 0 and count >= 3:
            result.append(17 | count - 3 << 5 if count <= 10 else 18 | count - 11 << 5)
        elif size != 0 and count >= 3:
            result.append(16 | count - 3 << 5)
        else:
            result.extend([size] * count)
        at, before = end, size
    return result

def compressobj(
    level: int = -1, method: int = 8, wbits: int = 15, memLevel: int = 8, strategy: int = 0,
    zdict: bytes | bytearray | None = None,
) -> Compress:
    wrap, bits = 1, wbits
    if wbits < 0:
        wrap, bits = 0, -wbits
    elif wbits > 15:
        wrap, bits = 2, wbits - 16
    is_wrong = bits == 8 and wrap != 1 or not 8 <= bits <= 15 or not 1 <= memLevel <= 9 or not 0 <= strategy <= 4
    if is_wrong or method != 8 or not -1 <= level <= 9:
        raise ValueError("Invalid initialization option")
    if zdict is not None and wrap == 2:
        raise ValueError("Invalid dictionary")
    RefuseLater(level != 0, "data that isn't compressed (level 0) is not supported yet")
    new = Compress(6 if level == -1 else level, max(bits, 9), memLevel, strategy, wrap)
    if zdict:
        new._set_dictionary(bytes(zdict))
    return new

def compress(data: bytes | bytearray, /, level: int = -1, wbits: int = 15) -> bytes:
    bits = abs(wbits) if wbits <= 15 else wbits - 16
    if not -1 <= level <= 9 or not 8 <= bits <= 15 or bits == 8 and wbits != 8:
        raise error("Bad compression level")
    made = compressobj(level, 8, wbits)
    return made.compress(data) + made.flush()

# Finds a symbol by the next bits: at once if its code is short, and by the numbers of codes of
# each size if it isn't.
@final
class _Codes:
    def __init__(self, sizes: list[int]) -> None:
        self.count = [0] * 16
        for size in sizes:
            self.count[size] += 1
        self.count[0] = 0
        self.longest = max(sizes) if sizes else 0
        # Greater than 0 if some bits stand for nothing, and less if there are too many codes.
        self.left = 1
        for size in range(1, 16):
            self.left = (self.left << 1) - self.count[size]
            if self.left < 0:
                break
        self.symbols: list[int] = []
        for size in range(1, self.longest + 1):
            for symbol, other in enumerate(sizes):
                if other == size:
                    self.symbols.append(symbol)
        self.short = [0] * 512
        if self.left < 0:
            return
        for symbol, code in enumerate(_codes_for(sizes)):
            size = sizes[symbol]
            if 0 < size <= 9:
                for at in range(code, 512, 1 << size):
                    self.short[at] = symbol << 4 | size

    # A code can only leave bits out if it is the only one, or if there is none.
    def is_wrong(self) -> bool:
        return self.left < 0 or self.left > 0 and self.longest > 1

    # The symbol and the size of its code, as one number. 0 needs more bits, and -1 is no code.
    def find(self, hold: int, held: int) -> int:
        code, first, index = 0, 0, 0
        for size in range(1, 16):
            if size > held:
                return 0
            code |= hold >> size - 1 & 1
            count = self.count[size]
            if code - count < first:
                return self.symbols[index + code - first] << 4 | size
            index += count
            first = first + count << 1
            code <<= 1
            if size >= self.longest:
                break
        return -1

_HEAD, _GZIP, _WORDS, _DICTIONARY, _BLOCK, _TABLE, _ORDERS, _SIZES, _STORED, _SYMBOL, _MATCH, _END, _DONE = range(13)

@final
class Decompress:
    __module__ = "zlib"

    def __init__(self, _wbits: int, _dictionary: bytes | None) -> None:
        self._wbits = _wbits
        self._dictionary = _dictionary
        self._state = _HEAD if _wbits >= 0 else _BLOCK
        # 0 is for nothing around the data, 1 for `zlib` and 2 for `gzip`.
        self._wrap = 0
        # What came out, after what matches can still go back to.
        self._out = bytearray()
        self._shown = 0
        self._most = 0
        # How far matches can go back, and where that is.
        self._window = 1 << (abs(_wbits) & 15 or 15)
        self._lowest = 0
        if _wbits < 0 and _dictionary is not None:
            self._out.extend(_dictionary)
            self._shown = len(_dictionary)
        self._hold = 0
        self._held = 0
        self._input = b""
        self._at = 0
        self._flags = 0
        self._is_last = False
        # How many bytes come as they are, or how many code sizes are known.
        self._count = 0
        self._sizes: list[int] = []
        self._wanted = (0, 0, 0)
        self._distance = 0
        self._letters = _Codes([])
        self._distances = _Codes([])
        self._sum = 1
        self._total = 0
        self._problem = ""
        self.unused_data = b""
        self.unconsumed_tail = b""
        self.eof = False

    def decompress(self, data: bytes | bytearray, /, max_length: int = 0) -> bytes:
        if max_length < 0:
            raise ValueError("max_length cannot be negative")
        if self.eof:
            raise error("Error -2 while decompressing data: inconsistent stream state")
        return self._run(bytes(data), max_length)

    def flush(self, length: int = 16384, /) -> bytes:
        if length <= 0:
            raise ValueError("length must be greater than zero")
        return b"" if self.eof else self._run(self.unconsumed_tail, 0)

    def copy(self) -> Decompress:
        if self.eof:
            raise ValueError("Inconsistent stream state")
        new = Decompress(self._wbits, self._dictionary)
        new._state = self._state
        new._wrap = self._wrap
        new._out = self._out.copy()
        new._shown = self._shown
        new._hold = self._hold
        new._held = self._held
        new._flags = self._flags
        new._is_last = self._is_last
        new._count = self._count
        new._sizes = self._sizes.copy()
        new._wanted = self._wanted
        new._distance = self._distance
        new._letters = self._letters
        new._distances = self._distances
        new._sum = self._sum
        new._total = self._total
        new._problem = self._problem
        new.unconsumed_tail = self.unconsumed_tail
        return new

    def _run(self, data: bytes, limit: int) -> bytes:
        self._input = data
        self._at = 0
        self._most = self._shown + limit if limit > 0 else 1 << 62
        self._lowest = max(self._shown - self._window, 0)
        while self._problem == "" and self._step():
            pass
        if self._problem != "":
            raise error(f"Error {self._problem}")
        done = bytes(self._out[self._shown:])
        self._check(done)
        if self._state == _END and self._ends():
            self._state = _DONE
        if self._problem != "":
            raise error(f"Error {self._problem}")
        rest = data[self._at:]
        self._input = b""
        if self._state == _DONE:
            self.eof = True
            self.unused_data = rest
            self.unconsumed_tail = b""
        else:
            self.unconsumed_tail = rest
        if len(self._out) > 65536:
            self._out = self._out[-32768:]
        self._shown = len(self._out)
        return done

    def _check(self, done: bytes) -> None:
        self._total += len(done)
        if self._wrap == 1:
            self._sum = adler32(done, self._sum)
        elif self._wrap == 2:
            self._sum = binascii.crc32(done, self._sum)

    def _fail(self, text: str) -> bool:
        self._problem = f"-3 while decompressing data: {text}"
        return False

    # Makes sure that there are so many bits, if there is enough input.
    def _need(self, bits: int) -> bool:
        while self._held < bits:
            if self._at == len(self._input):
                return False
            self._hold |= self._input[self._at] << self._held
            self._at += 1
            self._held += 8
        return True

    def _drop(self, bits: int) -> int:
        value = self._hold & (1 << bits) - 1
        self._hold >>= bits
        self._held -= bits
        return value

    # Goes on to the next state. Returns whether there is more to do.
    def _step(self) -> bool:
        state = self._state
        if state == _SYMBOL:
            return self._symbols()
        if state == _MATCH:
            return self._match()
        if state == _STORED:
            count = min(self._count, len(self._input) - self._at, self._most - len(self._out))
            self._out.extend(self._input[self._at:self._at + count])
            self._at += count
            self._count -= count
            if self._count == 0:
                self._state = _BLOCK
            return self._count == 0
        if state == _BLOCK:
            return self._block()
        if state == _TABLE:
            if not self._need(14):
                return False
            self._wanted = (self._drop(5) + 257, self._drop(5) + 1, self._drop(4) + 4)
            if self._wanted[0] > 286 or self._wanted[1] > 30:
                return self._fail("too many length or distance symbols")
            self._count = 0
            self._sizes = [0] * 19
            self._state = _ORDERS
            return True
        if state == _ORDERS:
            while self._count < self._wanted[2]:
                if not self._need(3):
                    return False
                self._sizes[_ORDER[self._count]] = self._drop(3)
                self._count += 1
            self._letters = _Codes(self._sizes)
            if self._letters.left != 0 and self._letters.longest != 0:
                return self._fail("invalid code lengths set")
            self._sizes = []
            self._state = _SIZES
            return True
        if state == _SIZES:
            return self._code_sizes()
        if state == _HEAD:
            return self._header()
        if state == _GZIP or state == _WORDS:
            return self._gzip()
        return state == _DICTIONARY and self._need_dictionary()

    def _header(self) -> bool:
        if not self._need(16):
            return False
        kind = self._wbits >> 4
        if kind >= 1 and self._hold == 0x8B1F:
            self._wrap = 2
            self._sum = binascii.crc32(b"\x1f\x8b")
            self._drop(16)
            self._state = _GZIP
            return True
        if kind == 1 or ((self._hold & 255) << 8 | self._hold >> 8) % 31 != 0:
            return self._fail("incorrect header check")
        if self._hold & 15 != 8:
            return self._fail("unknown compression method")
        bits = (self._hold >> 4 & 15) + 8
        if bits > 15 or self._wbits & 15 != 0 and bits > self._wbits & 15:
            return self._fail("invalid window size")
        self._wrap = 1
        if self._wbits & 15 == 0:
            self._window = 1 << bits
            self._lowest = max(self._shown - self._window, 0)
        self._state = _DICTIONARY if self._hold & 0x2000 else _BLOCK
        self._drop(16)
        return True

    def _need_dictionary(self) -> bool:
        if not self._need(32):
            return False
        known = self._dictionary
        if known is None:
            self._problem = "2 while decompressing data"
            return False
        if int.from_bytes(self._drop(32).to_bytes(4, "little"), "big") != adler32(known):
            self._problem = "-3 while setting zdict: invalid input data"
            return False
        self._state = _BLOCK
        kept = known[-32768:]
        self._out[:0] = kept
        self._shown += len(kept)
        self._lowest = max(self._shown - self._window, 0)
        self._most += len(kept)
        return True

    # Takes some bytes of the header, and notes them for its checksum.
    def _noted(self, count: int) -> int:
        value = self._drop(8 * count)
        if self._flags & 0x200:
            self._sum = binascii.crc32(value.to_bytes(count, "little"), self._sum)
        return value

    def _gzip(self) -> bool:
        if self._state == _GZIP:
            if self._count == 0:
                if not self._need(16):
                    return False
                if self._hold & 255 != 8:
                    return self._fail("unknown compression method")
                self._flags = self._hold & 0xFFFF
                if self._flags & 0xE000:
                    return self._fail("unknown header flags set")
                self._noted(2)
                self._count = 1
            while self._count < 3:
                if not self._need(24):
                    return False
                self._noted(3)
                self._count += 1
            self._count = -1
            self._state = _WORDS
        # Fields that nobody asks for: anything, a name, a comment, and a checksum.
        if self._flags & 0x400:
            if self._count == -1:
                if not self._need(16):
                    return False
                self._count = self._noted(2)
            while self._count > 0:
                if not self._need(8):
                    return False
                self._noted(1)
                self._count -= 1
            self._flags ^= 0x400
        for flag in (0x800, 0x1000):
            while self._flags & flag:
                if not self._need(8):
                    return False
                if self._noted(1) == 0:
                    self._flags ^= flag
        if self._flags & 0x200:
            if not self._need(16):
                return False
            if self._drop(16) != self._sum & 0xFFFF:
                return self._fail("header crc mismatch")
        self._sum = 0
        self._count = 0
        self._state = _BLOCK
        return True

    def _block(self) -> bool:
        if self._is_last and self._count == 0:
            self._drop(self._held & 7)
            self._state = _END
            return False
        if self._count == 0:
            if not self._need(3):
                return False
            self._is_last = self._drop(1) == 1
            kind = self._drop(2)
            if kind == 1:
                self._letters = _FIXED_LETTERS
                self._distances = _FIXED_PLACES
                self._state = _SYMBOL
                return True
            if kind == 2:
                self._state = _TABLE
                return True
            if kind == 3:
                return self._fail("invalid block type")
            self._drop(self._held & 7)
            self._count = -1
        if not self._need(32):
            return False
        size, other = self._drop(16), self._drop(16)
        if size != other ^ 0xFFFF:
            return self._fail("invalid stored block lengths")
        self._count = size
        self._state = _STORED
        return True

    # The sizes of all codes for letters, lengths and distances, which have a code themselves.
    def _code_sizes(self) -> bool:
        letters, distances, _ = self._wanted
        sizes = self._sizes
        while len(sizes) < letters + distances:
            found = self._letters.find(self._hold, self._held)
            while found == 0:
                if not self._need(self._held + 1):
                    return False
                found = self._letters.find(self._hold, self._held)
            # Without any codes, every bit stands for the size 0.
            size, symbol = (1, 0) if found == -1 else (found & 15, found >> 4)
            if symbol < 16:
                self._drop(size)
                sizes.append(symbol)
                continue
            extra = 2 if symbol == 16 else 3 if symbol == 17 else 7
            if not self._need(size + extra):
                return False
            self._drop(size)
            if symbol == 16 and not sizes:
                return self._fail("invalid bit length repeat")
            count = self._drop(extra) + (11 if symbol == 18 else 3)
            if len(sizes) + count > letters + distances:
                return self._fail("invalid bit length repeat")
            sizes.extend([sizes[-1] if symbol == 16 else 0] * count)
        if sizes[256] == 0:
            return self._fail("invalid code -- missing end-of-block")
        self._letters = _Codes(sizes[:letters])
        if self._letters.is_wrong():
            return self._fail("invalid literal/lengths set")
        self._distances = _Codes(sizes[letters:])
        if self._distances.is_wrong():
            return self._fail("invalid distances set")
        self._count = 0
        self._state = _SYMBOL
        return True

    def _symbols(self) -> bool:
        data, out = self._input, self._out
        short, far = self._letters.short, self._distances.short
        hold, held, at = self._hold, self._held, self._at
        # As long as there is enough of everything, nothing has to be looked at twice.
        end, room, lowest = len(data) - 8, self._most - 260, self._lowest
        while at < end and len(out) < room:
            while held < 48:
                hold |= data[at] << held
                at += 1
                held += 8
            found = short[hold & 511]
            if found == 0:
                found = self._letters.find(hold, held)
                if found == -1:
                    return self._fail("invalid literal/length code")
            symbol, size = found >> 4, found & 15
            hold >>= size
            held -= size
            if symbol < 256:
                out.append(symbol)
                continue
            if symbol == 256:
                self._hold, self._held, self._at = hold, held, at
                self._give_back()
                self._state = _BLOCK
                return True
            if symbol > 285:
                return self._fail("invalid literal/length code")
            extra = _LENGTH_BITS[symbol - 257]
            length = _LENGTHS[symbol - 257] + (hold & (1 << extra) - 1)
            hold >>= extra
            held -= extra
            found = far[hold & 511]
            if found == 0:
                found = self._distances.find(hold, held)
            symbol = found >> 4
            if found == -1 or symbol > 29:
                return self._fail("invalid distance code")
            hold >>= found & 15
            held -= found & 15
            extra = _DISTANCE_BITS[symbol]
            distance = _DISTANCES[symbol] + (hold & (1 << extra) - 1)
            hold >>= extra
            held -= extra
            start = len(out) - distance
            if start < lowest:
                return self._fail("invalid distance too far back")
            if distance >= length:
                out.extend(out[start:start + length])
            else:
                for place in range(start, start + length):
                    out.append(out[place])
        self._hold, self._held, self._at = hold, held, at
        self._give_back()
        return self._next_symbol()

    # Whole bytes of the input that nobody used are input again.
    def _give_back(self) -> None:
        count = min(self._held >> 3, self._at)
        self._at -= count
        self._held -= count << 3
        self._hold &= (1 << self._held) - 1

    # Reads one symbol, bit by bit.
    def _next_symbol(self) -> bool:
        found = self._letters.find(self._hold, self._held)
        while found == 0:
            if not self._need(self._held + 1):
                return False
            found = self._letters.find(self._hold, self._held)
        symbol, size = found >> 4, found & 15
        if found == -1 or symbol > 285:
            return self._fail("invalid literal/length code")
        if symbol < 256:
            self._drop(size)
            self._count = symbol
            self._distance = 0
            self._state = _MATCH
            return True
        if symbol == 256:
            self._drop(size)
            self._state = _BLOCK
            return True
        extra = _LENGTH_BITS[symbol - 257]
        if not self._need(size + extra):
            return False
        used = size + extra
        length = _LENGTHS[symbol - 257] + (self._hold >> size & (1 << extra) - 1)
        found = self._distances.find(self._hold >> used, self._held - used)
        while found == 0:
            if not self._need(self._held + 1):
                return False
            found = self._distances.find(self._hold >> used, self._held - used)
        symbol = found >> 4
        if found == -1 or symbol > 29:
            return self._fail("invalid distance code")
        used += found & 15
        extra = _DISTANCE_BITS[symbol]
        if not self._need(used + extra):
            return False
        self._drop(used)
        self._distance = _DISTANCES[symbol] + self._drop(extra)
        self._count = length
        self._state = _MATCH
        return True

    # Copies a match, or a single byte if there is no distance, as far as there is room.
    def _match(self) -> bool:
        out, most = self._out, self._most
        if len(out) >= most:
            return False
        if self._distance == 0:
            out.append(self._count)
        else:
            if self._distance > len(out) - self._lowest:
                return self._fail("invalid distance too far back")
            count = min(self._count, most - len(out))
            start = len(out) - self._distance
            for at in range(start, start + count):
                out.append(out[at])
            self._count -= count
            if self._count > 0:
                return False
        self._count = 0
        self._state = _SYMBOL
        return True

    # What comes after the data has to fit to it.
    def _ends(self) -> bool:
        if self._wrap == 0:
            return True
        if self._count == 0:
            if not self._need(32):
                return False
            if int.from_bytes(self._drop(32).to_bytes(4, "little"), "big" if self._wrap == 1 else "little") != self._sum:
                return self._fail("incorrect data check")
            self._count = 1
        if self._wrap == 2:
            if not self._need(32):
                return False
            if self._drop(32) != self._total & 0xFFFFFFFF:
                return self._fail("incorrect length check")
        return True

_FIXED_LETTERS: _Codes = _Codes(_FIXED)
_FIXED_PLACES: _Codes = _Codes([5] * 32)

def decompressobj(wbits: int = 15, zdict: bytes | bytearray | None = None) -> Decompress:
    if not (-15 <= wbits <= -8 or 0 <= wbits < 48 and not 0 < wbits & 15 < 8):
        raise ValueError("Invalid initialization option")
    return Decompress(wbits, None if zdict is None else bytes(zdict))

def decompress(data: bytes | bytearray, /, wbits: int = 15, bufsize: int = 16384) -> bytes:
    if bufsize < 0:
        raise ValueError("bufsize cannot be negative")
    if not (-15 <= wbits <= -8 or 0 <= wbits < 48 and not 0 < wbits & 15 < 8):
        raise error("Error -2 while preparing to decompress data: inconsistent stream state")
    made = Decompress(wbits, None)
    result = made.decompress(data)
    if not made.eof:
        raise error("Error -5 while decompressing data: incomplete or truncated stream")
    return result
