# Data in the format of `bzip2`. Which codes it takes and how it orders equal parts is what the
# C library does, so the results are the same to the byte.
from builtins.streams import _PackedFile, _Packer, _Unpacker
from io import BufferedIOBase, TextIOBase
from io import _text_over
from typing import Literal, StrPath, final

def RefuseLater(allowed: bool, text: str) -> None: ...

def BzipRuns(numbers: list[int], data: bytes, block: bytearray, most: int, is_last: int) -> int: ...
def BzipTurn(block: bytearray, room: bytearray) -> int: ...
def BzipFront(block: bytearray, symbols: list[int], uses: list[int]) -> None: ...
def BzipKinds(symbols: list[int], sizes: list[int], kinds: bytearray, uses: list[int]) -> None: ...
def BzipWrite(
    numbers: list[int], symbols: list[int], kinds: bytearray, codes: list[int], out: bytearray
) -> None: ...
def BzipTable(sizes: list[int], tables: list[int], which: int) -> None: ...
def BzipSymbols(
    numbers: list[int], data: bytearray, kinds: bytearray, tables: list[int], recent: bytearray, block: bytearray
) -> int: ...
def BzipOutput(numbers: list[int], block: bytearray, out: bytearray, most: int) -> None: ...

# The checksum of this format has its bits in the opposite order.
def _turned(checksum: int) -> int:
    return int(f"{checksum:032b}"[::-1], 2)

_BLOCK = 0x314159265359
_END = 0x177245385090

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
class BZ2Compressor(_Packer):
    __module__ = "_bz2"

    def __init__(self, compresslevel: int = 9, /) -> None:
        if not 1 <= compresslevel <= 9:
            raise ValueError("compresslevel must be between 1 and 9")
        self._most = 100000 * compresslevel - 19
        self._block = bytearray()
        # The place in the data, the last byte, how often it was there, and the checksum before it.
        self._runs = [0, 0, 0, 0]
        self._all = 0
        self._out = bytearray(b"BZh" + bytes([48 + compresslevel]))
        self._hold = 0
        self._held = 0
        self._is_done = False

    def compress(self, data: bytes | bytearray, /) -> bytes:
        if self._is_done:
            raise ValueError("Compressor has been flushed")
        self._add(bytes(data), False)
        return self._take()

    def flush(self) -> bytes:
        if self._is_done:
            raise ValueError("Repeated call to flush()")
        self._is_done = True
        self._add(b"", True)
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

    def _add(self, data: bytes, is_last: bool) -> None:
        self._runs[0] = 0
        while BzipRuns(self._runs, data, self._block, self._most, int(is_last)) == 1:
            self._end_block()

    # Whole bytes only go out with the next bits, so a block may lack its last ones for a while.
    def _write(self, value: int, bits: int) -> None:
        while self._held >= 8:
            self._held -= 8
            self._out.append(self._hold >> self._held)
            self._hold &= (1 << self._held) - 1
        self._hold = self._hold << bits | value
        self._held += bits

    def _end_block(self) -> None:
        crc = _turned(self._runs[3])
        self._runs[3] = 0
        self._all = (self._all << 1 & 0xFFFFFFFF | self._all >> 31) ^ crc
        self._write(_BLOCK >> 24, 24)
        self._write(_BLOCK & 0xFFFFFF, 24)
        self._write(crc >> 16, 16)
        self._write(crc & 0xFFFF, 16)
        self._write(0, 1)
        block = self._block
        size = len(block)
        self._write(BzipTurn(block, bytearray(8 * size + 136 + 4 * (65537 if size >= 10000 else size // 32 + 2))), 24)
        symbols = [0] * (size + 1)
        uses = [0] * 514
        BzipFront(block, symbols, uses)
        self._write_symbols(symbols, uses)
        self._block = bytearray()

    def _write_symbols(self, symbols: list[int], uses: list[int]) -> None:
        is_used = [count > 0 for count in uses[:256]]
        alphabet = is_used.count(True) + 2
        for size in (256, 16):
            for start in range(0, 256, size):
                if True in is_used[start:start + size]:
                    bits = 0
                    for part in range(start, start + size, size // 16):
                        bits = bits << 1 | int(True in is_used[part:part + size // 16])
                    self._write(bits, 16)
        kinds, tables = _tables_for(symbols, uses[256:256 + alphabet])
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
        codes: list[int] = []
        for sizes in tables:
            codes += [code << 8 | size for code, size in zip(_codes_for(sizes), sizes)] + [0] * (258 - alphabet)
        numbers = [self._hold, self._held]
        BzipWrite(numbers, symbols, kinds, codes, self._out)
        self._hold, self._held = numbers[0], numbers[1]

# Which of the tables each fifty symbols take, and the sizes of the codes in each table.
def _tables_for(symbols: list[int], uses: list[int]) -> tuple[bytearray, list[list[int]]]:
    total, alphabet = len(symbols), len(uses)
    count = 2 if total < 200 else 3 if total < 600 else 4 if total < 1200 else 5 if total < 2400 else 6
    # Each table has room for all symbols that there can be.
    sizes = [15] * (258 * count)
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
            sizes[258 * (part - 1) + symbol] = 0
        start = end
        left -= sum
    kinds = bytearray((total + 49) // 50)
    often = [0] * (258 * count)
    tables: list[list[int]] = []
    for _ in range(4):
        BzipKinds(symbols, sizes, kinds, often)
        tables = [_code_sizes(often[start:start + alphabet]) for start in range(0, 258 * count, 258)]
        for number, own in enumerate(tables):
            sizes[258 * number:258 * number + alphabet] = own
    return kinds, tables

def compress(data: bytes | bytearray, compresslevel: int = 9) -> bytes:
    made = BZ2Compressor(compresslevel)
    return made.compress(data) + made.flush()

_START, _HEADER, _USED, _TABLES, _SYMBOLS, _OUTPUT = range(6)

@final
class BZ2Decompressor(_Unpacker):
    __module__ = "_bz2"

    def __init__(self) -> None:
        super().__init__()
        self._state = _START
        self._input = bytearray()
        # The next bit of the input, and where the current part starts.
        self._at = 0
        self._most = 0
        self._all = 0
        self._wanted = 0
        self._first = 0
        self._bytes = bytearray()
        self._kinds = bytearray()
        self._tables: list[int] = []
        # The next bit, the number of symbols, the zeros that their last digits stand for, the value of
        # the next digit, how large the block can be, and where it starts.
        self._symbols = [0, 0, 0, 1, 0, 0]
        self._data = bytearray()
        # The next place, how many are left, how often the last byte was there, how often it still has to
        # be written, the checksum, and the byte.
        self._places = [0, 0, 0, 0, 0, 0]
        self._is_broken = False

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
            self._bytes = bytearray()
            for group in range(16):
                if groups >> 15 - group & 1:
                    bits = self._bits(16)
                    self._bytes.extend([16 * group + bit for bit in range(16) if bits >> 15 - bit & 1])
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
        self._kinds = bytearray()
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
        self._tables = [0] * (1326 * count)
        for number in range(count):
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
            BzipTable(sizes, self._tables, number)
        self._data = bytearray()
        self._symbols = [0, 0, 0, 1, self._most, self._first]
        self._state = _SYMBOLS
        return True

    # Reads the symbols of a block as far as they are there.
    def _read_symbols(self) -> bool:
        numbers = self._symbols
        numbers[0] = self._at
        found = BzipSymbols(numbers, self._input, self._kinds, self._tables, self._bytes, self._data)
        self._at = numbers[0]
        if found <= 0:
            return self._fail() if found < 0 else False
        self._places = [numbers[5], len(self._data) // 4, 0, 0, 0, 0]
        self._state = _OUTPUT
        return True

    # Writes what the block stands for. Returns whether all of it is there.
    def _write_out(self, out: bytearray, room: int) -> bool:
        BzipOutput(self._places, self._data, out, room)
        _, left, run, repeat, checksum, _ = self._places
        if left > 0 or repeat > 0:
            return False
        crc = _turned(checksum)
        if crc != self._wanted or run == 4:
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

class BZ2File(_PackedFile):
    def __init__(self, filename: StrPath | BufferedIOBase, mode: str = "r", *, compresslevel: int = 9) -> None:
        self._is_ready = False
        if not 1 <= compresslevel <= 9:
            raise ValueError("compresslevel must be between 1 and 9")
        kind = (mode or "rb").replace("b", "", 1)
        if kind not in ("r", "w", "a", "x"):
            raise ValueError(f"Invalid mode: {mode!r}")
        writer: BZ2Compressor | None = None if kind == "r" else BZ2Compressor(compresslevel)
        super().__init__(filename, kind, writer)

    def __enter__(self) -> BZ2File:
        self._check()
        return self

    def _new_reader(self) -> _Unpacker:
        return BZ2Decompressor() if self._is_reading else _Unpacker()

    def _begin(self, data: bytes) -> bytes | None:
        reader = BZ2Decompressor()
        self._reader = reader
        try:
            return reader.decompress(data, 131072)
        except OSError:
            # What follows can be something else.
            if reader._state == _START:
                return None
            raise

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
