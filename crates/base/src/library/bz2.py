# Later: BZ2File.peek BZ2File.read1 BZ2File.readinto BZ2File.readinto1 BZ2File.detach
# Data in the format of `bzip2`. Which codes it takes and how it orders equal parts is what the
# C library does, so the results are the same to the byte. Only a large block that is the same part
# a few times can start with another one of them.
from io import BufferedIOBase, TextIOBase, UnsupportedOperation
from io import _BufferedFile, _MadeFile, _opened, _text_over
from typing import Literal, StrPath, final

def RefuseLater(allowed: bool, text: str) -> None: ...

def _crc_table() -> list[int]:
    table: list[int] = []
    for byte in range(256):
        value = byte << 24
        for _ in range(8):
            value = value << 1 ^ (0x04C11DB7 if value & 0x80000000 else 0)
        table.append(value & 0xFFFFFFFF)
    return table

_CRC: list[int] = _crc_table()
_BLOCK = 0x314159265359
_END = 0x177245385090

# Sorts all rotations of a block. Those that are the same come in the order of the C library,
# which is why this sorts by twice as many bytes each time, and with its steps.
@final
class _Rotations:
    def __init__(self, block: bytearray) -> None:
        size = len(block)
        self.order = [0] * size
        self.ranks = [0] * size
        self.starts = bytearray(size + 1)
        self.starts[size] = 1
        ends = [0] * 257
        for byte in block:
            ends[byte] += 1
        for byte in range(1, 257):
            ends[byte] += ends[byte - 1]
        for at in range(size):
            byte = block[at]
            ends[byte] -= 1
            self.order[ends[byte]] = at
        for byte in range(256):
            self.starts[ends[byte]] = 1
        width = 1
        while True:
            self._rank(width)
            is_done = self._sort_groups()
            width *= 2
            if width > size or is_done:
                break

    def _rank(self, width: int) -> None:
        order, ranks, starts, size = self.order, self.ranks, self.starts, len(self.order)
        start = 0
        for at in range(size):
            if starts[at]:
                start = at
            place = order[at] - width
            ranks[place if place >= 0 else place + size] = start

    # Sorts everything that is still the same. Returns whether nothing is.
    def _sort_groups(self) -> bool:
        order, ranks, starts, size = self.order, self.ranks, self.starts, len(self.order)
        is_done = True
        low = 0
        while low < size:
            high = low
            while starts[high + 1] == 0:
                high += 1
            if high > low:
                is_done = False
                self._sort(low, high)
                before = -1
                for at in range(low, high + 1):
                    rank = ranks[order[at]]
                    if rank != before:
                        starts[at] = 1
                        before = rank
            low = high + 1
        return is_done

    def _insert(self, low: int, high: int, step: int) -> None:
        order, ranks = self.order, self.ranks
        for at in range(high - step, low - 1, -1):
            moved = order[at]
            rank = ranks[moved]
            to = at + step
            while to <= high and rank > ranks[order[to]]:
                order[to - step] = order[to]
                to += step
            order[to - step] = moved

    def _swap(self, one: int, other: int) -> None:
        order = self.order
        moved = order[one]
        order[one] = order[other]
        order[other] = moved

    def _sort(self, first: int, last: int) -> None:
        order, ranks = self.order, self.ranks
        waiting = [(first, last)]
        chance = 0
        while waiting:
            low, high = waiting.pop()
            if high - low < 10:
                if high - low > 3:
                    self._insert(low, high, 4)
                self._insert(low, high, 1)
                continue
            chance = (chance * 7621 + 1) % 32768
            middle = ranks[order[low if chance % 3 == 0 else low + high >> 1 if chance % 3 == 1 else high]]
            # What is the same as the one in the middle goes to both ends first.
            left, right, same_left, same_right = low, high, low, high
            while True:
                while left <= right:
                    rank = ranks[order[left]]
                    if rank > middle:
                        break
                    if rank == middle:
                        self._swap(left, same_left)
                        same_left += 1
                    left += 1
                while left <= right:
                    rank = ranks[order[right]]
                    if rank < middle:
                        break
                    if rank == middle:
                        self._swap(right, same_right)
                        same_right -= 1
                    right -= 1
                if left > right:
                    break
                self._swap(left, right)
                left += 1
                right -= 1
            if same_right < same_left:
                continue
            count = min(same_left - low, left - same_left)
            for at in range(count):
                self._swap(low + at, left - count + at)
            count = min(high - same_right, same_right - right)
            for at in range(count):
                self._swap(left + at, high - count + 1 + at)
            below = low + left - same_left - 1
            above = high - (same_right - right) + 1
            if below - low > high - above:
                waiting.append((low, below))
                waiting.append((above, high))
            else:
                waiting.append((above, high))
                waiting.append((low, below))

# The sizes of the codes for symbols that occur so often.
def _code_sizes(uses: list[int]) -> list[int]:
    count = len(uses)
    # The lowest eight bits say how deep the tree below is.
    weights = [0] + [max(number, 1) << 8 for number in uses] + [0] * count
    while True:
        heap = [0]
        parents = [-1] * (2 * count + 1)
        for symbol in range(1, count + 1):
            _up(heap, symbol, weights)
        node = count
        while len(heap) > 2:
            one = _pop(heap, weights)
            other = _pop(heap, weights)
            node += 1
            parents[one] = node
            parents[other] = node
            depth = max(weights[one] & 255, weights[other] & 255) + 1
            weights[node] = (weights[one] >> 8) + (weights[other] >> 8) << 8 | depth
            _up(heap, node, weights)
        sizes: list[int] = []
        for symbol in range(1, count + 1):
            size, at = 0, symbol
            while parents[at] >= 0:
                at = parents[at]
                size += 1
            sizes.append(size)
        if max(sizes) <= 17:
            return sizes
        for symbol in range(1, count + 1):
            weights[symbol] = (weights[symbol] >> 8) // 2 + 1 << 8

def _up(heap: list[int], node: int, weights: list[int]) -> None:
    at = len(heap)
    heap.append(node)
    while weights[node] < weights[heap[at >> 1]]:
        heap[at] = heap[at >> 1]
        at >>= 1
    heap[at] = node

def _pop(heap: list[int], weights: list[int]) -> int:
    first = heap[1]
    moved = heap.pop()
    if len(heap) == 1:
        return first
    at = 1
    while 2 * at < len(heap):
        below = 2 * at
        if below + 1 < len(heap) and weights[heap[below + 1]] < weights[heap[below]]:
            below += 1
        if weights[moved] < weights[heap[below]]:
            break
        heap[at] = heap[below]
        at = below
    heap[at] = moved
    return first

def _codes_for(sizes: list[int]) -> list[int]:
    codes = [0] * len(sizes)
    code = 0
    for size in range(min(sizes), max(sizes) + 1):
        for symbol, other in enumerate(sizes):
            if other == size:
                codes[symbol] = code
                code += 1
        code <<= 1
    return codes

@final
class BZ2Compressor:
    __module__ = "_bz2"

    def __init__(self, compresslevel: int = 9, /) -> None:
        if not 1 <= compresslevel <= 9:
            raise ValueError("compresslevel must be between 1 and 9")
        self._most = 100000 * compresslevel - 19
        self._block = bytearray()
        self._byte = -1
        self._run = 0
        self._crc = 0xFFFFFFFF
        self._all = 0
        self._out = bytearray(b"BZh" + bytes([48 + compresslevel]))
        self._hold = 0
        self._held = 0
        self._is_done = False

    def compress(self, data: bytes | bytearray, /) -> bytes:
        if self._is_done:
            raise ValueError("Compressor has been flushed")
        for byte in bytes(data):
            if byte == self._byte and 0 < self._run < 255:
                self._run += 1
                continue
            self._end_run()
            self._byte = byte
            self._run = 1
            if len(self._block) >= self._most:
                self._end_block()
        return self._take()

    def flush(self) -> bytes:
        if self._is_done:
            raise ValueError("Repeated call to flush()")
        self._is_done = True
        self._end_run()
        if self._block:
            self._end_block()
        self._write(_END >> 24, 24)
        self._write(_END & 0xFFFFFF, 24)
        self._write(self._all >> 16, 16)
        self._write(self._all & 0xFFFF, 16)
        self._write(0, -self._held & 7)
        self._write(0, 0)
        return self._take()

    def _take(self) -> bytes:
        done = b"" if len(self._out) == 4 and not self._is_done else bytes(self._out)
        if done:
            self._out = bytearray()
        return done

    # Four of the same come with the number of those that follow.
    def _end_run(self) -> None:
        if self._run == 0:
            return
        for _ in range(self._run):
            self._crc = self._crc << 8 & 0xFFFFFFFF ^ _CRC[self._crc >> 24 ^ self._byte]
        self._block.extend(bytes([self._byte]) * min(self._run, 4))
        if self._run >= 4:
            self._block.append(self._run - 4)
        self._run = 0

    # Whole bytes only go out with the next bits, so a block may lack its last ones for a while.
    def _write(self, value: int, bits: int) -> None:
        while self._held >= 8:
            self._held -= 8
            self._out.append(self._hold >> self._held)
            self._hold &= (1 << self._held) - 1
        self._hold = self._hold << bits | value
        self._held += bits

    def _end_block(self) -> None:
        crc = self._crc ^ 0xFFFFFFFF
        self._crc = 0xFFFFFFFF
        self._all = (self._all << 1 & 0xFFFFFFFF | self._all >> 31) ^ crc
        self._write(_BLOCK >> 24, 24)
        self._write(_BLOCK & 0xFFFFFF, 24)
        self._write(crc >> 16, 16)
        self._write(crc & 0xFFFF, 16)
        self._write(0, 1)
        block = self._block
        order = _Rotations(block).order
        self._write(order.index(0), 24)
        is_used = [False] * 256
        for byte in block:
            is_used[byte] = True
        self._write_symbols(_moved_to_front(block, order, is_used), is_used)
        self._block = bytearray()

    def _write_symbols(self, symbols: list[int], is_used: list[bool]) -> None:
        for size in (256, 16):
            for start in range(0, 256, size):
                if True in is_used[start:start + size]:
                    bits = 0
                    for part in range(start, start + size, size // 16):
                        bits = bits << 1 | int(True in is_used[part:part + size // 16])
                    self._write(bits, 16)
        kinds, tables = _tables_for(symbols, is_used.count(True) + 2)
        self._write(len(tables), 3)
        self._write(len(kinds), 15)
        recent = list(range(len(tables)))
        for kind in kinds:
            at = recent.index(kind)
            self._write((1 << at) - 1 << 1, at + 1)
            recent.insert(0, recent.pop(at))
        for sizes in tables:
            current = sizes[0]
            self._write(current, 5)
            for size in sizes:
                while current < size:
                    self._write(2, 2)
                    current += 1
                while current > size:
                    self._write(3, 2)
                    current -= 1
                self._write(0, 1)
        codes = [_codes_for(sizes) for sizes in tables]
        for number, kind in enumerate(kinds):
            own, sizes = codes[kind], tables[kind]
            for at in range(50 * number, min(50 * number + 50, len(symbols))):
                self._write(own[symbols[at]], sizes[symbols[at]])

# Says how long ago each byte was there. The symbols 0 and 1 are the digits of a number of zeros.
def _moved_to_front(block: bytearray, order: list[int], is_used: list[bool]) -> list[int]:
    recent = [byte for byte in range(256) if is_used[byte]]
    end = len(recent) + 1
    symbols: list[int] = []
    zeros = 0
    for place in order:
        byte = block[place - 1]
        if byte == recent[0]:
            zeros += 1
            continue
        while zeros > 0:
            symbols.append(1 - (zeros & 1))
            zeros = zeros - 1 >> 1
        at = 0
        while byte != recent[0]:
            at += 1
            moved = recent[at]
            recent[at] = recent[0]
            recent[0] = moved
        symbols.append(at + 1)
    while zeros > 0:
        symbols.append(1 - (zeros & 1))
        zeros = zeros - 1 >> 1
    symbols.append(end)
    return symbols

# Which of the tables each fifty symbols take, and the sizes of the codes in each table.
def _tables_for(symbols: list[int], alphabet: int) -> tuple[list[int], list[list[int]]]:
    total = len(symbols)
    count = 2 if total < 200 else 3 if total < 600 else 4 if total < 1200 else 5 if total < 2400 else 6
    uses = [0] * alphabet
    for symbol in symbols:
        uses[symbol] += 1
    tables = [[15] * alphabet for _ in range(count)]
    start, left = 0, total
    for part in range(count, 0, -1):
        wanted = left // part
        end, sum = start, 0
        while sum < wanted and end < alphabet:
            sum += uses[end]
            end += 1
        if end - 1 > start and part != count and part != 1 and (count - part) % 2 == 1:
            end -= 1
            sum -= uses[end]
        for symbol in range(start, end):
            tables[part - 1][symbol] = 0
        start = end
        left -= sum
    kinds: list[int] = []
    for _ in range(4):
        kinds = []
        often = [[0] * alphabet for _ in range(count)]
        for start in range(0, total, 50):
            end = min(start + 50, total)
            best, kind = 1 << 30, 0
            for number, sizes in enumerate(tables):
                cost = 0
                for at in range(start, end):
                    cost += sizes[symbols[at]]
                if cost < best:
                    best, kind = cost, number
            kinds.append(kind)
            own = often[kind]
            for at in range(start, end):
                own[symbols[at]] += 1
        tables = [_code_sizes(own) for own in often]
    return kinds, tables

def compress(data: bytes | bytearray, compresslevel: int = 9) -> bytes:
    made = BZ2Compressor(compresslevel)
    return made.compress(data) + made.flush()

# Finds a symbol by the next bits.
@final
class _Table:
    def __init__(self, sizes: list[int]) -> None:
        self.shortest = min(sizes)
        self.symbols: list[int] = []
        # For each size, the first number that is too large for a code, and what to add to a
        # code for its place among the symbols.
        self.limits = [0] * 22
        self.places = [0] * 22
        code = 0
        for size in range(1, 21):
            first = len(self.symbols)
            for symbol, other in enumerate(sizes):
                if other == size:
                    self.symbols.append(symbol)
            self.places[size] = first - code
            code += len(self.symbols) - first
            self.limits[size] = code
            code <<= 1

_START, _HEADER, _USED, _TABLES, _SYMBOLS, _OUTPUT = range(6)

@final
class BZ2Decompressor:
    __module__ = "_bz2"

    def __init__(self) -> None:
        self._state = _START
        self._input = bytearray()
        # The next bit of the input, and where the current part starts.
        self._at = 0
        self._most = 0
        self._all = 0
        self._crc = 0
        self._wanted = 0
        self._first = 0
        self._bytes: list[int] = []
        self._kinds: list[int] = []
        self._tables: list[_Table] = []
        self._count = 0
        self._zeros = 0
        self._digit = 1
        self._data: list[int] = []
        self._next = 0
        self._left = 0
        self._byte = -1
        self._run = 0
        self._repeat = 0
        self._is_broken = False
        self.eof = False
        self.unused_data = b""
        self.needs_input = True

    def decompress(self, data: bytes | bytearray, max_length: int = -1) -> bytes:
        if self.eof:
            raise EOFError("End of stream already reached")
        self._input.extend(bytes(data))
        out = bytearray()
        # The C library stops where its buffer ends if there is no more input.
        end, step = 32768, 65536
        while True:
            if self._state == _OUTPUT:
                room = end if max_length < 0 else min(end, max_length)
                if not self._write_out(out, room):
                    self.needs_input = self._at + 7 >> 3 >= len(self._input)
                    if self.needs_input or len(out) == max_length:
                        break
                    end += step
                    step *= 4
                    continue
                self._state = _HEADER
            elif not self._read():
                break
            if self._is_broken:
                break
        if self._is_broken:
            raise OSError("Invalid data stream")
        used = self._at >> 3
        if self.eof:
            self.unused_data = bytes(self._input[self._at + 7 >> 3:])
            self._input = bytearray()
            self.needs_input = False
        elif used > 0:
            self._input = self._input[used:]
            self._at -= 8 * used
        return bytes(out)

    def _fail(self) -> bool:
        self._is_broken = True
        return False

    def _bits(self, count: int) -> int:
        value = 0
        for _ in range(count):
            value = value << 1 | self._input[self._at >> 3] >> 7 - (self._at & 7) & 1
            self._at += 1
        return value

    def _has(self, bits: int) -> bool:
        return 8 * len(self._input) - self._at >= bits

    # Reads the next part of the format if all of it is there.
    def _read(self) -> bool:
        self.needs_input = True
        start = self._at
        if self._state == _START:
            for at, wanted in enumerate(b"BZh"):
                if at < len(self._input) and self._input[at] != wanted:
                    return self._fail()
            if not self._has(32):
                return False
            self._most = self._bits(32) & 255
            if not 49 <= self._most <= 57:
                return self._fail()
            self._most = (self._most - 48) * 100000
            self._state = _HEADER
            return True
        if self._state == _HEADER:
            return self._read_header()
        if self._state == _USED:
            if not self._has(16):
                return False
            groups = self._bits(16)
            if not self._has(16 * groups.bit_count()):
                self._at = start
                return False
            self._bytes = []
            for group in range(16):
                if groups >> 15 - group & 1:
                    bits = self._bits(16)
                    self._bytes += [16 * group + bit for bit in range(16) if bits >> 15 - bit & 1]
            if not self._bytes:
                return self._fail()
            self._state = _TABLES
            return True
        if self._state == _TABLES:
            if self._read_tables():
                return True
            if not self._is_broken:
                self._at = start
            return False
        return self._read_symbols()

    def _read_header(self) -> bool:
        start = self._at
        magic = 0
        for at in range(40, -1, -8):
            if not self._has(8):
                self._at = start
                return False
            magic = magic << 8 | self._bits(8)
            if magic != _BLOCK >> at and magic != _END >> at:
                return self._fail()
        if not self._has(57 if magic == _BLOCK else 32):
            self._at = start
            return False
        self._wanted = self._bits(32)
        if magic == _END:
            if self._wanted != self._all:
                return self._fail()
            self.eof = True
            return False
        RefuseLater(self._bits(1) == 0, "blocks of old versions of `bzip2` are not supported yet")
        self._first = self._bits(24)
        if self._first > 10 + self._most:
            return self._fail()
        self._state = _USED
        return True

    def _read_tables(self) -> bool:
        if not self._has(3):
            return False
        count = self._bits(3)
        if not 2 <= count <= 6:
            return self._fail()
        if not self._has(15):
            return False
        total = self._bits(15)
        if total == 0:
            return self._fail()
        self._kinds = []
        recent = list(range(count))
        for _ in range(total):
            at = 0
            while True:
                if not self._has(1):
                    return False
                if self._bits(1) == 0:
                    break
                at += 1
                if at >= count:
                    return self._fail()
            recent.insert(0, recent.pop(at))
            self._kinds.append(recent[0])
        self._tables = []
        for _ in range(count):
            if not self._has(5):
                return False
            size = self._bits(5)
            sizes: list[int] = []
            for _ in range(len(self._bytes) + 2):
                while True:
                    if not 1 <= size <= 20:
                        return self._fail()
                    if not self._has(1):
                        return False
                    if self._bits(1) == 0:
                        break
                    if not self._has(1):
                        return False
                    size += 1 - 2 * self._bits(1)
                sizes.append(size)
            self._tables.append(_Table(sizes))
        self._data = []
        self._count = 0
        self._zeros = 0
        self._digit = 1
        self._state = _SYMBOLS
        return True

    # Reads the symbols of a block as far as they are there.
    def _read_symbols(self) -> bool:
        data, recent, source = self._data, self._bytes, self._input
        end, bits, at = len(recent) + 1, 8 * len(source), self._at
        while True:
            if self._count >= 50 * len(self._kinds):
                return self._fail()
            table = self._tables[self._kinds[self._count // 50]]
            size, code, place = 0, 0, at
            while size < table.shortest or code >= table.limits[size]:
                if place == bits:
                    self._at = at
                    return False
                if size == 20:
                    return self._fail()
                code = code << 1 | source[place >> 3] >> 7 - (place & 7) & 1
                place += 1
                size += 1
            place_of = code + table.places[size]
            if not 0 <= place_of < len(table.symbols):
                return self._fail()
            symbol = table.symbols[place_of]
            at = place
            self._count += 1
            if symbol <= 1:
                if self._digit >= 2097152:
                    return self._fail()
                self._zeros += self._digit << symbol
                self._digit *= 2
                continue
            if self._zeros > 0:
                if len(data) + self._zeros > self._most:
                    return self._fail()
                data.extend([recent[0]] * self._zeros)
                self._zeros = 0
                self._digit = 1
            if symbol == end:
                break
            if len(data) >= self._most:
                return self._fail()
            moved = recent.pop(symbol - 1)
            recent.insert(0, moved)
            data.append(moved)
        self._at = at
        if self._first >= len(data):
            return self._fail()
        starts = [0] * 257
        for byte in data:
            starts[byte + 1] += 1
        for byte in range(1, 257):
            starts[byte] += starts[byte - 1]
        # Next to each byte goes the place of the one after it.
        for place, value in enumerate(data):
            byte = value & 255
            data[starts[byte]] |= place << 8
            starts[byte] += 1
        self._next = data[self._first] >> 8
        self._left = len(data)
        self._run = 0
        self._repeat = 0
        self._crc = 0xFFFFFFFF
        self._state = _OUTPUT
        return True

    # Writes what the block stands for. Returns whether all of it is there.
    def _write_out(self, out: bytearray, room: int) -> bool:
        data, crc, byte = self._data, self._crc, self._byte
        while True:
            while self._repeat > 0 and len(out) < room:
                out.append(byte)
                crc = crc << 8 & 0xFFFFFFFF ^ _CRC[crc >> 24 ^ byte]
                self._repeat -= 1
            if self._left == 0 or self._repeat > 0 or len(out) >= room and self._run != 4:
                break
            entry = data[self._next]
            self._next = entry >> 8
            self._left -= 1
            entry &= 255
            if self._run == 4:
                self._run = 0
                self._repeat = entry
                continue
            self._run = self._run + 1 if entry == byte and self._run > 0 else 1
            byte = entry
            self._repeat = 1
        self._crc = crc
        self._byte = byte
        if self._left > 0 or self._repeat > 0:
            return False
        crc ^= 0xFFFFFFFF
        if crc != self._wanted or self._run == 4:
            self._is_broken = True
        self._all = (self._all << 1 & 0xFFFFFFFF | self._all >> 31) ^ crc
        return True

def decompress(data: bytes | bytearray) -> bytes:
    left = bytes(data)
    result = bytearray()
    is_first = True
    while left:
        reader = BZ2Decompressor()
        try:
            result.extend(reader.decompress(left))
        except OSError:
            # What follows can be something else.
            if not is_first and reader._state == _START:
                break
            raise
        is_first = False
        if not reader.eof:
            raise ValueError("Compressed data ended before the end-of-stream marker was reached")
        left = reader.unused_data
    return bytes(result)

class BZ2File(_MadeFile):
    def __init__(self, filename: StrPath | BufferedIOBase, mode: str = "r", *, compresslevel: int = 9) -> None:
        super().__init__()
        self._is_ready = False
        if not 1 <= compresslevel <= 9:
            raise ValueError("compresslevel must be between 1 and 9")
        kind = (mode or "rb").replace("b", "", 1)
        if kind not in ("r", "w", "a", "x"):
            raise ValueError(f"Invalid mode: {mode!r}")
        self._is_reading = kind == "r"
        self._is_own = isinstance(filename, str)
        self._name = ""
        self._file: BufferedIOBase = _opened(filename, kind) if isinstance(filename, str) else filename
        if isinstance(filename, str):
            self._name = filename
        elif isinstance(filename, _BufferedFile):
            self._name = filename.name
        self._reader = BZ2Decompressor()
        self._rest = b""
        self._writer: BZ2Compressor | None = None if self._is_reading else BZ2Compressor(compresslevel)
        # From here on, the object can end by itself.
        self._is_ready = True

    def __enter__(self) -> BZ2File:
        self._check()
        return self

    @property
    def mode(self) -> str:
        return "rb" if self._is_reading else "wb"

    @property
    def name(self) -> str:
        self._check()
        return self._name

    def _check_reads(self, what: str) -> None:
        self._check()
        if not self._is_reading:
            is_seek = what == "seek"
            raise UnsupportedOperation(
                "Seeking is only supported on files open for reading" if is_seek else "File not open for reading"
            )

    def _more(self) -> bytes:
        while True:
            is_new = self._reader.eof
            data = self._reader.unused_data if is_new else b""
            if not data and (is_new or self._reader.needs_input):
                data = self._file.read(131072)
                if not data:
                    if is_new:
                        return b""
                    raise EOFError("Compressed file ended before the end-of-stream marker was reached")
            if is_new:
                self._reader = BZ2Decompressor()
                try:
                    part = self._reader.decompress(data, 131072)
                except OSError:
                    # What follows can be something else.
                    if self._reader._state == _START:
                        return b""
                    raise
            else:
                part = self._reader.decompress(data, 131072)
            if part:
                return part

    def _restart(self) -> None:
        self._file.seek(0)
        self._reader = BZ2Decompressor()

    def write(self, data: bytes | bytearray) -> int:
        self._check()
        if self._writer is None:
            raise UnsupportedOperation("File not open for writing")
        self._file.write(self._writer.compress(data))
        self._place += len(data)
        return len(data)

    def seekable(self) -> bool:
        self._check()
        return self._is_reading and self._file.seekable()

    def fileno(self) -> int:
        self._check()
        return self._file.fileno()

    def close(self) -> None:
        if self._is_closed:
            return
        if self._writer is not None:
            self._file.write(self._writer.flush())
        self._is_closed = True
        if self._is_own:
            self._file.close()

    # This runs when nobody needs the file any more.
    def _give_up(self) -> None:
        if not self._is_ready:
            return
        try:
            self.close()
        except (OSError, ValueError):
            pass

def open(
    filename: StrPath | BufferedIOBase, mode: Literal["rt", "wt", "at", "xt", "tr", "tw", "ta", "tx", "t"],
    compresslevel: int = 9, encoding: str | None = None, errors: str | None = None, newline: str | None = None,
) -> TextIOBase:
    file = BZ2File(filename, mode.replace("t", ""), compresslevel=compresslevel)
    return _text_over(file, file.name, encoding, errors, newline)

def open(
    filename: StrPath | BufferedIOBase, mode: str = "rb", compresslevel: int = 9, encoding: str | None = None,
    errors: str | None = None, newline: str | None = None,
) -> BZ2File:
    if "t" in mode:
        if "b" in mode:
            raise ValueError(f"Invalid mode: {mode!r}")
        RefuseLater(False, "a mode for text that is only known while the program runs is not supported yet")
    for name, value in (("encoding", encoding), ("errors", errors), ("newline", newline)):
        if value is not None:
            raise ValueError(f"Argument '{name}' not supported in binary mode")
    return BZ2File(filename, mode, compresslevel=compresslevel)
