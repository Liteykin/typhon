# Later: LZMACompressor compress LZMAFile.peek LZMAFile.read1 LZMAFile.readinto LZMAFile.readinto1 LZMAFile.detach
# Reads data in the formats `xz` and `lzma`.
import binascii
from hashlib import sha256
from io import BufferedIOBase, TextIOBase, UnsupportedOperation
from io import _BufferedFile, _MadeFile, _opened, _text_over
from typing import Literal, StrPath, final

def RefuseLater(allowed: bool, text: str) -> None: ...

FORMAT_AUTO, FORMAT_XZ, FORMAT_ALONE, FORMAT_RAW = range(4)
CHECK_NONE = 0
CHECK_CRC32 = 1
CHECK_CRC64 = 4
CHECK_SHA256 = 10
CHECK_ID_MAX = 15
CHECK_UNKNOWN = 16
FILTER_DELTA = 3
FILTER_X86 = 4
FILTER_POWERPC = 5
FILTER_IA64 = 6
FILTER_ARM = 7
FILTER_ARMTHUMB = 8
FILTER_SPARC = 9
FILTER_LZMA2 = 33
FILTER_LZMA1 = 4611686018427387905
MF_HC3 = 3
MF_HC4 = 4
MF_BT2 = 18
MF_BT3 = 19
MF_BT4 = 20
MODE_FAST = 1
MODE_NORMAL = 2
PRESET_DEFAULT = 6
PRESET_EXTREME = 2147483648

class LZMAError(Exception):
    __module__ = "_lzma"

_SHORT = "Compressed file ended before the end-of-stream marker was reached"
_BROKEN = "Corrupt input data"
_UNKNOWN = "Input format not supported by decoder"
_MAGIC = b"\xfd7zXZ\0"
_ODD = "Invalid or unsupported options"

def is_check_supported(check_id: int, /) -> bool:
    return check_id in (CHECK_NONE, CHECK_CRC32, CHECK_CRC64, CHECK_SHA256)

# Where the chances of each kind of decision start, in one list.
_IS_MATCH = 0
_IS_REPEAT = 192
_IS_FIRST = 204
_IS_SECOND = 216
_IS_THIRD = 228
_IS_LONG = 240
_SLOTS = 432
_MIDDLE = 688
_ALIGN = 816
_LENGTH = 832
_REPEAT_LENGTH = 1346
_LETTERS = 1860

# Decodes symbols, each of which is a byte or a copy of what was there before.
@final
class _Symbols:
    def __init__(self) -> None:
        self.out = bytearray()
        # Bytes that matches can go back to, and the most that they may.
        self.known = 0
        self.size = 4096
        self.source = bytearray()
        self.at = 0
        self.end = 0
        self.is_short = False
        self._range = 0
        self._code = 0
        self._chances: list[int] = []
        self._letter_bits = 0
        self._place_bits = 0
        self._letter_places = 0
        self._places = 0
        self._state = 0
        self._recent = (0, 0, 0, 0)
        # What is left of a match.
        self.left = 0

    def set_properties(self, value: int) -> bool:
        if value > 224:
            return False
        letters, rest = value % 9, value // 9
        places = rest % 5
        if letters + places > 4:
            return False
        self._letter_bits = letters
        self._letter_places = (1 << places) - 1
        self._place_bits = rest // 5
        self._places = (1 << self._place_bits) - 1
        self.reset()
        return True

    def reset(self) -> None:
        self._state = 0
        self._recent = (0, 0, 0, 0)
        self._chances = [1024] * (_LETTERS + 0x300 * (self._letter_places + 1 << self._letter_bits))

    # The first five bytes of a part.
    def start(self) -> bool:
        first = self.source[self.at]
        self._range = 0xFFFFFFFF
        self._code = int.from_bytes(self.source[self.at + 1:self.at + 5], "big")
        self.at += 5
        return first == 0

    # Whether the next byte is there, if one is needed.
    def has_next(self) -> bool:
        return self._range >= 0x1000000 or self.at < self.end

    def is_finished(self) -> bool:
        if self._range < 0x1000000 and self.at < self.end:
            self._range <<= 8
            self._code = self._code << 8 | self.source[self.at]
            self.at += 1
        return self._code == 0

    def _bit(self, place: int) -> int:
        if self._range < 0x1000000:
            if self.at == self.end:
                self.is_short = True
                return 0
            self._range <<= 8
            self._code = self._code << 8 | self.source[self.at]
            self.at += 1
        chance = self._chances[place]
        bound = (self._range >> 11) * chance
        if self._code < bound:
            self._range = bound
            self._chances[place] = chance + (2048 - chance >> 5)
            return 0
        self._range -= bound
        self._code -= bound
        self._chances[place] = chance - (chance >> 5)
        return 1

    def _number(self, start: int, bits: int) -> int:
        value = 1
        for _ in range(bits):
            value = value << 1 | self._bit(start + value)
        return value - (1 << bits)

    # The same with the lowest bit first.
    def _reversed(self, start: int, bits: int) -> int:
        value, result = 1, 0
        for at in range(bits):
            bit = self._bit(start + value)
            value = value << 1 | bit
            result |= bit << at
        return result

    def _length(self, start: int, place: int) -> int:
        if self._bit(start) == 0:
            return self._number(start + 2 + (place << 3), 3)
        if self._bit(start + 1) == 0:
            return self._number(start + 130 + (place << 3), 3) + 8
        return self._number(start + 258, 8) + 16

    def _distance(self, length: int) -> int:
        slot = self._number(_SLOTS + (min(length, 3) << 6), 6)
        if slot < 4:
            return slot
        bits = (slot >> 1) - 1
        base = (2 | slot & 1) << bits
        if slot < 14:
            return base + self._reversed(_MIDDLE + base - slot - 1, bits)
        value = 0
        for _ in range(bits - 4):
            if self._range < 0x1000000:
                if self.at == self.end:
                    self.is_short = True
                    return 0
                self._range <<= 8
                self._code = self._code << 8 | self.source[self.at]
                self.at += 1
            self._range >>= 1
            value <<= 1
            if self._code >= self._range:
                self._code -= self._range
                value |= 1
        return base + (value << 4) + self._reversed(_ALIGN, 4)

    # Reads one symbol. A byte is written at once, and a match goes to `left`. Returns whether
    # there was one: -1 stands for the end, and -2 for data that can't be right.
    def _next(self) -> int:
        out, state = self.out, self._state
        place = self.known & self._places
        if self._bit(_IS_MATCH + (state << 4) + place) == 0:
            before = out[-1] if self.known > 0 else 0
            context = (self.known & self._letter_places) << self._letter_bits | before >> 8 - self._letter_bits
            start = _LETTERS + 0x300 * context
            symbol = 1
            if state >= 7:
                # The byte that a match would have given says something about this one.
                other = out[-1 - self._recent[0]]
                while symbol < 256:
                    other <<= 1
                    wanted = other >> 8 & 1
                    bit = self._bit(start + (wanted + 1 << 8) + symbol)
                    symbol = symbol << 1 | bit
                    if bit != wanted:
                        break
            while symbol < 256:
                symbol = symbol << 1 | self._bit(start + symbol)
            if self.is_short:
                return 0
            out.append(symbol & 255)
            self.known += 1
            self._state = 0 if state < 4 else state - 3 if state < 10 else state - 6
            return 1
        first, second, third, fourth = self._recent
        if self._bit(_IS_REPEAT + state) == 0:
            length = self._length(_LENGTH, place)
            distance = self._distance(length)
            if self.is_short:
                return 0
            self._recent = (distance, first, second, third)
            self._state = 7 if state < 7 else 10
            if distance == 0xFFFFFFFF:
                return -1
        else:
            if self.known == 0:
                return -2
            if self._bit(_IS_FIRST + state) == 0:
                if self._bit(_IS_LONG + (state << 4) + place) == 0:
                    if self.is_short:
                        return 0
                    self._state = 9 if state < 7 else 11
                    self.left = 1
                    return 1
            elif self._bit(_IS_SECOND + state) == 0:
                self._recent = (second, first, third, fourth)
            elif self._bit(_IS_THIRD + state) == 0:
                self._recent = (third, first, second, fourth)
            else:
                self._recent = (fourth, first, second, third)
            length = self._length(_REPEAT_LENGTH, place)
            if self.is_short:
                return 0
            self._state = 8 if state < 7 else 11
        self.left = length + 2
        return 1

    # Goes on until there are so many bytes, the input ends or something is wrong. Returns what
    # `_next` does.
    def run(self, wanted: int) -> int:
        out = self.out
        while True:
            if self.left > 0:
                count = min(self.left, wanted - len(out))
                start = len(out) - 1 - self._recent[0]
                if self._recent[0] >= min(self.known, self.size):
                    return -2
                for at in range(start, start + count):
                    out.append(out[at])
                self.known += count
                self.left -= count
            if len(out) >= wanted:
                return 1
            if self.end - self.at < 24:
                return self._last(wanted)
            result = self._next()
            if result < 0:
                return result

    # The same if the input can end in a symbol. That symbol is read again when there is more.
    def _last(self, wanted: int) -> int:
        out, done = self.out, 0
        kept = (len(out), self.known, self.at, self._range, self._code, self._state, self._recent)
        chances = self._chances.copy()
        limit = -1
        while True:
            result = 1
            while done != limit and len(out) < wanted:
                result = self._next()
                if result <= 0:
                    break
                done += 1
                if self.left > 0:
                    if self._recent[0] >= min(self.known, self.size):
                        return -2
                    count = min(self.left, wanted - len(out))
                    start = len(out) - 1 - self._recent[0]
                    for at in range(start, start + count):
                        out.append(out[at])
                    self.known += count
                    self.left -= count
            if not self.is_short:
                return result if done != limit else 0
            self.is_short = False
            limit = done
            done = 0
            size, self.known, self.at, self._range, self._code, self._state, self._recent = kept
            del out[size:]
            self._chances = chances
            self.left = 0

    # Whether the next symbol is the mark for the end. If it isn't, nothing happens.
    def ends(self) -> bool:
        if self.left > 0:
            return False
        kept = (len(self.out), self.known, self.at, self._range, self._code, self._state, self._recent)
        chances = self._chances.copy()
        if self._next() == -1:
            return True
        size, self.known, self.at, self._range, self._code, self._state, self._recent = kept
        del self.out[size:]
        self._chances = chances
        self.left = 0
        self.is_short = False
        return False

def _crc64_tables() -> tuple[list[int], list[int]]:
    low, high = [0] * 256, [0] * 256
    for byte in range(256):
        one, other = byte, 0
        for _ in range(8):
            is_odd = one & 1 == 1
            one = one >> 1 | (other & 1) << 31
            other >>= 1
            if is_odd:
                one ^= 0xD7870F42
                other ^= 0xC96C5795
        low[byte] = one
        high[byte] = other
    return low, high

_CRC64: tuple[list[int], list[int]] = _crc64_tables()

_HEAD, _FIRST, _BLOCK, _CHUNK, _PLAIN, _CODED, _PADDING, _CHECK, _INDEX, _FOOT, _STREAM, _DONE = range(12)

@final
class LZMADecompressor:
    __module__ = "_lzma"

    def __init__(self, format: int = 0, memlimit: int | None = None, filters: list[dict[str, int]] | None = None) -> None:
        RefuseLater(memlimit is None, "`memlimit` is not supported yet")
        if format == FORMAT_RAW:
            if filters is None:
                raise ValueError("Must specify filters for FORMAT_RAW")
            RefuseLater(False, "`FORMAT_RAW` is not supported yet")
        elif filters is not None:
            raise ValueError("Cannot specify filters except with FORMAT_RAW")
        if not 0 <= format <= 3:
            raise ValueError(f"Invalid container format: {format}")
        self._format = format
        self._state = _FIRST if format == FORMAT_ALONE else _HEAD
        self._input = bytearray()
        self._at = 0
        self._symbols = _Symbols()
        self._shown = 0
        self._most = 0
        # What a chunk still has to give, and all that a block or a file has to.
        self._left = 0
        self._after = 0
        self._total = -1
        self._needs_properties = True
        self._needs_reset = True
        self._start = 0
        self._packed = 0
        self._unpacked = 0
        self._given = (-1, -1)
        self._blocks: list[tuple[int, int]] = []
        self._size = 0
        self._crc = 0
        self._crc_high = 0
        self._hash = sha256()
        self._problem = ""
        # Whether only the last byte of the older format is missing.
        self._is_ending = False
        self.check = CHECK_NONE if format == FORMAT_ALONE else CHECK_UNKNOWN
        self.eof = False
        self.needs_input = True
        self.unused_data = b""

    def decompress(self, data: bytes | bytearray, max_length: int = -1) -> bytes:
        if self.eof:
            raise EOFError("Already at end of stream")
        self._input.extend(bytes(data))
        symbols = self._symbols
        self._most = 1 << 62 if max_length < 0 else self._shown + max_length
        while self._problem == "" and self._step():
            pass
        if self._problem != "":
            raise LZMAError(self._problem)
        done = bytes(symbols.out[self._shown:])
        if len(symbols.out) > 2 * symbols.size + 65536:
            del symbols.out[:len(symbols.out) - symbols.size]
        self._shown = len(symbols.out)
        self.eof = self._state == _DONE
        if self.eof:
            self.unused_data = bytes(self._input[self._at:])
            self._input = bytearray()
            self.needs_input = False
            return done
        # Everything that is left belongs to a part that isn't complete, unless there is no room.
        self.needs_input = len(done) != max_length
        if self._at > 0:
            del self._input[:self._at]
            self._start -= self._at
            self._at = 0
        return done

    def _fail(self, text: str) -> bool:
        self._problem = text
        return False

    def _has(self, count: int) -> bool:
        return len(self._input) - self._at >= count

    def _take(self, count: int) -> bytes:
        part = bytes(self._input[self._at:self._at + count])
        self._at += count
        return part

    # A number in groups of seven bits. Returns -1 if there is more of it, and -2 if it is wrong.
    def _read_number(self, end: int) -> int:
        value = 0
        for shift in range(0, 63, 7):
            if self._at >= end:
                return -1
            byte = self._input[self._at]
            self._at += 1
            value |= (byte & 127) << shift
            if byte < 128:
                return -2 if byte == 0 and shift > 0 else value
        return -2

    def _step(self) -> bool:
        state = self._state
        if state == _CODED:
            return self._decode()
        if state == _CHUNK:
            return self._read_chunk()
        if state == _PLAIN:
            out = self._symbols.out
            count = min(self._left, len(self._input) - self._at, self._most - len(out))
            if count > 0:
                self._note(self._input[self._at:self._at + count])
                out.extend(self._input[self._at:self._at + count])
                self._symbols.known += count
                self._at += count
                self._left -= count
            if self._left == 0:
                self._state = _CHUNK
            return self._left == 0
        if state == _STREAM:
            return self._decode_all()
        if state == _HEAD:
            return self._read_head()
        if state == _BLOCK:
            return self._read_block()
        if state == _PADDING:
            size = self._at - self._start
            while size % 4 != 0:
                if not self._has(1):
                    return False
                if self._take(1) != b"\0":
                    return self._fail(_BROKEN)
                size += 1
            self._state = _CHECK
            return True
        if state == _CHECK:
            return self._read_check()
        if state == _INDEX:
            return self._read_index()
        if state == _FOOT:
            return self._read_foot()
        return state == _FIRST and self._read_first()

    def _read_head(self) -> bool:
        if self._format == FORMAT_AUTO and self._has(1) and self._input[self._at] != 0xFD:
            self._state = _FIRST
            self.check = CHECK_NONE
            return True
        if not self._has(12):
            return False
        head = self._take(12)
        if not head.startswith(_MAGIC):
            return self._fail(_UNKNOWN)
        if binascii.crc32(head[6:8]) != int.from_bytes(head[8:12], "little"):
            return self._fail(_BROKEN)
        if head[6] != 0 or head[7] > 15:
            return self._fail(_ODD)
        self.check = head[7]
        self._state = _BLOCK
        return True

    def _read_block(self) -> bool:
        if not self._has(1):
            return False
        first = self._input[self._at]
        if first == 0:
            self._state = _INDEX
            return True
        size = (first + 1) * 4
        if not self._has(size):
            return False
        start = self._at
        end = start + size - 4
        if binascii.crc32(bytes(self._input[start:end])) != int.from_bytes(self._input[end:end + 4], "little"):
            return self._fail(_BROKEN)
        flags = self._input[start + 1]
        self._at = start + 2
        if flags & 0x3C:
            return self._fail(_ODD)
        packed = self._read_number(end) if flags & 0x40 else -3
        unpacked = self._read_number(end) if flags & 0x80 else -3
        if packed in (-1, -2, 0) or unpacked in (-1, -2):
            return self._fail(_BROKEN)
        self._given = (packed, unpacked)
        kind, properties = self._read_number(end), self._read_number(end)
        if kind < 0 or properties < 0:
            return self._fail(_BROKEN)
        RefuseLater(flags & 3 == 0 and kind == FILTER_LZMA2, "filters other than `FILTER_LZMA2` are not supported yet")
        if properties != 1 or self._at >= end or self._input[self._at] > 40:
            return self._fail(_ODD)
        bits = self._input[self._at]
        self._symbols.size = 0xFFFFFFFF if bits == 40 else (2 | bits & 1) << bits // 2 + 11
        for at in range(self._at + 1, end):
            if self._input[at] != 0:
                return self._fail(_ODD)
        self._at = end + 4
        self._start = self._at
        self._size = size
        self._unpacked = 0
        self._crc = 0 if self.check == CHECK_CRC32 else 0xFFFFFFFF
        self._crc_high = 0xFFFFFFFF
        self._hash = sha256()
        self._needs_properties = True
        self._needs_reset = True
        self._state = _CHUNK
        return True

    def _note(self, data: bytearray) -> None:
        self._unpacked += len(data)
        if self.check == CHECK_CRC32:
            self._crc = binascii.crc32(data, self._crc)
        elif self.check == CHECK_CRC64:
            (low, high), one, other = _CRC64, self._crc, self._crc_high
            for byte in data:
                at = (one ^ byte) & 255
                one = one >> 8 ^ (other & 255) << 24 ^ low[at]
                other = other >> 8 ^ high[at]
            self._crc = one
            self._crc_high = other
        elif self.check == CHECK_SHA256:
            self._hash.update(data)

    def _read_chunk(self) -> bool:
        if not self._has(1):
            return False
        kind = self._input[self._at]
        symbols = self._symbols
        if kind == 0:
            self._at += 1
            self._packed = self._at - self._start
            packed, unpacked = self._given
            if packed >= 0 and packed != self._packed or unpacked >= 0 and unpacked != self._unpacked:
                return self._fail(_BROKEN)
            self._state = _PADDING
            return True
        if 2 < kind < 128 or self._needs_reset and kind != 1 and kind < 0xE0:
            return self._fail(_BROKEN)
        if self._needs_properties and 128 <= kind < 0xC0:
            return self._fail(_BROKEN)
        size = 3 if kind < 128 else 6 if kind >= 0xC0 else 5
        if not self._has(size):
            return False
        head = self._take(size)
        if kind == 1 or kind >= 0xE0:
            symbols.known = 0
            self._needs_reset = False
        if kind < 128:
            self._left = int.from_bytes(head[1:3], "big") + 1
            self._state = _PLAIN
            return True
        self._left = ((kind & 31) << 16) + int.from_bytes(head[1:3], "big") + 1
        self._after = int.from_bytes(head[3:5], "big") + 1
        if kind >= 0xC0:
            if not symbols.set_properties(head[5]):
                return self._fail(_BROKEN)
            self._needs_properties = False
        elif kind >= 0xA0:
            symbols.reset()
        # The numbers at the start are read with the first symbols.
        self._total = -1
        self._state = _CODED
        return True

    def _decode(self) -> bool:
        symbols = self._symbols
        if self._total < 0:
            if self._after < 5:
                return self._fail(_BROKEN)
            if not self._has(5):
                return False
            symbols.source = self._input
            symbols.at = self._at
            if not symbols.start():
                return self._fail(_BROKEN)
            self._at = symbols.at
            self._after -= 5
            self._total = 0
        out = symbols.out
        symbols.source = self._input
        symbols.at = self._at
        is_whole = self._has(self._after)
        symbols.end = self._at + self._after if is_whole else len(self._input)
        before = len(out)
        wanted = min(before + self._left, self._most)
        result = symbols.run(wanted) if wanted > before else 1
        count = len(out) - before
        if count > 0:
            self._note(out[before:])
        self._left -= count
        is_done = self._left == 0 and result == 1 and symbols.has_next()
        if is_done and not symbols.is_finished():
            return self._fail(_BROKEN)
        self._after -= symbols.at - self._at
        self._at = symbols.at
        # A chunk has to end with its last symbol, and the other way around.
        if result < 0 or result == 0 and is_whole or is_done and (self._after > 0 or symbols.left > 0):
            return self._fail(_BROKEN)
        if not is_done:
            return self._fail(_BROKEN) if is_whole and self._left == 0 else False
        self._state = _CHUNK
        return True

    def _read_check(self) -> bool:
        kind = self.check
        size = 0 if kind == 0 else 4 << (kind - 1) // 3
        if not self._has(size):
            return False
        given = self._take(size)
        if kind == CHECK_CRC32 and int.from_bytes(given, "little") != self._crc:
            return self._fail(_BROKEN)
        if kind == CHECK_CRC64:
            low, high = int.from_bytes(given[:4], "little"), int.from_bytes(given[4:], "little")
            if low ^ 0xFFFFFFFF != self._crc or high ^ 0xFFFFFFFF != self._crc_high:
                return self._fail(_BROKEN)
        if kind == CHECK_SHA256 and given != self._hash.digest():
            return self._fail(_BROKEN)
        self._blocks.append((self._size + self._packed + size, self._unpacked))
        self._state = _BLOCK
        return True

    # The sizes of all blocks once more.
    def _read_index(self) -> bool:
        start, end = self._at, len(self._input)
        self._at += 1
        count = self._read_number(end)
        if count >= 0 and count != len(self._blocks):
            return self._fail(_BROKEN)
        for packed, unpacked in self._blocks:
            for wanted in (packed, unpacked):
                if count >= 0:
                    found = self._read_number(end)
                    if found != wanted:
                        count = -2 if found >= 0 else found
        if count == -2:
            return self._fail(_BROKEN)
        size = self._at - start + 3 & -4
        if count == -1 or end - start < size + 4:
            self._at = start
            return False
        data = bytes(self._input[start:start + size])
        if data[self._at - start:].strip(b"\0") or binascii.crc32(data) != int.from_bytes(
            self._input[start + size:start + size + 4], "little"
        ):
            return self._fail(_BROKEN)
        self._at = start + size + 4
        self._left = size + 4
        self._state = _FOOT
        return True

    def _read_foot(self) -> bool:
        if not self._has(12):
            return False
        foot = self._take(12)
        if foot[10:] != b"YZ" or binascii.crc32(foot[4:10]) != int.from_bytes(foot[:4], "little"):
            return self._fail(_BROKEN)
        size = (int.from_bytes(foot[4:8], "little") + 1) * 4
        if size != self._left or foot[8] != 0 or foot[9] != self.check:
            return self._fail(_BROKEN)
        self._state = _DONE
        return False

    # The header of a file of the older format, which has a single part.
    def _read_first(self) -> bool:
        symbols = self._symbols
        if self._has(1) and not symbols.set_properties(self._input[self._at]):
            return self._fail(_UNKNOWN)
        if not self._has(18):
            return False
        head = self._take(13)
        size = int.from_bytes(head[1:5], "little")
        is_unknown = head[5:] == b"\xff" * 8
        total = int.from_bytes(head[5:12], "little")
        if self._format == FORMAT_AUTO:
            # Anything can start like this, so only what others write counts.
            is_usual = size == 0xFFFFFFFF or size.bit_count() <= 1 or size.bit_count() == 2 and size & size << 1 != 0
            if not is_usual or not is_unknown and (head[12] != 0 or total >= 1 << 38):
                return self._fail(_UNKNOWN)
        symbols.size = max(size, 4096)
        self._total = -1 if is_unknown else total
        symbols.source = self._input
        symbols.at = self._at
        if not symbols.start():
            return self._fail(_BROKEN)
        self._at = symbols.at
        self._state = _STREAM
        return True

    def _decode_all(self) -> bool:
        symbols = self._symbols
        out = symbols.out
        before = len(out)
        symbols.source = self._input
        symbols.at = self._at
        symbols.end = len(self._input)
        if self._is_ending:
            if symbols.has_next():
                if not symbols.is_finished():
                    return self._fail(_BROKEN)
                self._at = symbols.at
                self._state = _DONE
            return False
        wanted = self._most if self._total < 0 else min(self._most, before + self._total)
        result = symbols.run(wanted) if wanted > before else 1
        if result == 1 and self._total < 0 and symbols.ends():
            result = -1
        self._at = symbols.at
        if self._total >= 0:
            self._total -= len(out) - before
        if self._total == 0 and result == 1:
            if symbols.left > 0:
                return self._fail(_BROKEN)
            if not symbols.has_next():
                return False
            if not symbols.is_finished():
                # The mark for the end can be there too.
                result = symbols.run(len(out) + 1)
                if result == 1:
                    return self._fail(_BROKEN)
                self._at = symbols.at
            else:
                result = -1
        if result == -2:
            return self._fail(_BROKEN)
        if result == -1:
            if self._total > 0:
                return self._fail(_BROKEN)
            if not symbols.has_next():
                self._is_ending = True
                return False
            if not symbols.is_finished():
                return self._fail(_BROKEN)
            self._at = symbols.at
            self._state = _DONE
        return False

def decompress(
    data: bytes | bytearray, format: int = 0, memlimit: int | None = None, filters: list[dict[str, int]] | None = None
) -> bytes:
    left = bytes(data)
    result = bytearray()
    is_first = True
    while True:
        reader = LZMADecompressor(format, memlimit, filters)
        try:
            result.extend(reader.decompress(left))
        except LZMAError as error:
            # What follows can be something else.
            if not is_first and (str(error) == _UNKNOWN or not left.startswith(_MAGIC)):
                break
            raise
        if not reader.eof:
            raise LZMAError("Compressed data ended before the end-of-stream marker was reached")
        is_first = False
        left = reader.unused_data
        if not left:
            break
    return bytes(result)

class LZMAFile(_MadeFile):
    def __init__(
        self, filename: StrPath | BufferedIOBase | None = None, mode: str = "r", *, format: int | None = None,
        check: int = -1, preset: int | None = None, filters: list[dict[str, int]] | None = None,
    ) -> None:
        super().__init__()
        if mode in ("r", "rb"):
            if check != -1:
                raise ValueError("Cannot specify an integrity check when opening a file for reading")
            if preset is not None:
                raise ValueError("Cannot specify a preset compression level when opening a file for reading")
        elif mode in ("w", "wb", "a", "ab", "x", "xb"):
            RefuseLater(False, "writing files with `lzma` is not supported yet")
        else:
            raise ValueError(f"Invalid mode: {mode!r}")
        if filename is None:
            raise TypeError("filename must be a str, bytes, file or PathLike object")
        self._is_own = isinstance(filename, str)
        self._name = ""
        self._file: BufferedIOBase = _opened(filename, "r") if isinstance(filename, str) else filename
        if isinstance(filename, str):
            self._name = filename
        elif isinstance(filename, _BufferedFile):
            self._name = filename.name
        self._format = FORMAT_AUTO if format is None else format
        self._reader = LZMADecompressor(self._format, None, filters)

    def __enter__(self) -> LZMAFile:
        self._check()
        return self

    @property
    def mode(self) -> str:
        return "rb"

    @property
    def name(self) -> str:
        self._check()
        return self._name

    def _more(self) -> bytes:
        while True:
            is_new = self._reader.eof
            data = self._reader.unused_data if is_new else b""
            if not data and (is_new or self._reader.needs_input):
                data = self._file.read(131072)
                if not data:
                    if is_new:
                        return b""
                    raise EOFError(_SHORT)
            if is_new:
                self._reader = LZMADecompressor(self._format)
                try:
                    part = self._reader.decompress(data, 131072)
                except LZMAError as error:
                    # What follows can be something else.
                    if str(error) == _UNKNOWN or not data.startswith(_MAGIC):
                        return b""
                    raise
            else:
                part = self._reader.decompress(data, 131072)
            if part:
                return part

    def _restart(self) -> None:
        self._file.seek(0)
        self._reader = LZMADecompressor(self._format)

    def write(self, data: bytes | bytearray) -> int:
        self._check()
        raise UnsupportedOperation("File not open for writing")

    def seekable(self) -> bool:
        self._check()
        return self._file.seekable()

    def fileno(self) -> int:
        self._check()
        return self._file.fileno()

    def close(self) -> None:
        if self._is_closed:
            return
        self._is_closed = True
        if self._is_own:
            self._file.close()

def open(
    filename: StrPath | BufferedIOBase, mode: Literal["rt", "wt", "at", "xt", "tr", "tw", "ta", "tx"], *,
    format: int | None = None, check: int = -1, preset: int | None = None,
    filters: list[dict[str, int]] | None = None, encoding: str | None = None, errors: str | None = None,
    newline: str | None = None,
) -> TextIOBase:
    file = LZMAFile(filename, mode.replace("t", ""), format=format, check=check, preset=preset, filters=filters)
    return _text_over(file, file.name, encoding, errors, newline)

def open(
    filename: StrPath | BufferedIOBase, mode: str = "rb", *, format: int | None = None, check: int = -1,
    preset: int | None = None, filters: list[dict[str, int]] | None = None, encoding: str | None = None,
    errors: str | None = None, newline: str | None = None,
) -> LZMAFile:
    if "t" in mode:
        if "b" in mode:
            raise ValueError(f"Invalid mode: {mode!r}")
        RefuseLater(False, "a mode for text that is only known while the program runs is not supported yet")
    for name, value in (("encoding", encoding), ("errors", errors), ("newline", newline)):
        if value is not None:
            raise ValueError(f"Argument '{name}' not supported in binary mode")
    return LZMAFile(filename, mode, format=format, check=check, preset=preset, filters=filters)
