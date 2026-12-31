# The formats `xz` and `lzma`: what is around the data. The runtime writes and reads the data itself.
import binascii
from binascii import _checksum
from hashlib import sha256
from io import BufferedIOBase, TextIOBase, _text_over
from builtins.streams import _PackedFile, _Packer, _Unpacker
from typing import Literal, StrPath, final

def RefuseLater(allowed: bool, text: str) -> None: ...

def LzmaSize(settings: list[int], expected: int) -> int: ...

def LzmaWrite(state: bytearray, settings: list[int], data: bytes, expected: int, is_last: int) -> bytes: ...

def LzmaHead() -> int: ...

def LzmaRead(
    numbers: list[int], state: bytearray, data: bytearray, end: int, until: int, may_end: int
) -> int: ...

def LzmaDelta(data: bytes, before: bytes, is_back: int) -> bytes: ...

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

_BROKEN = "Corrupt input data"
_UNKNOWN = "Input format not supported by decoder"
_MAGIC = b"\xfd7zXZ\0"
_ODD = "Invalid or unsupported options"
_TOO_MUCH = "Memory usage limit exceeded"

def is_check_supported(check_id: int, /) -> bool:
    return check_id in (CHECK_NONE, CHECK_CRC32, CHECK_CRC64, CHECK_SHA256)

# What is written behind each block, to find damaged data.
@final
class _Check:
    def __init__(self, kind: int) -> None:
        self.size = 0 if kind == CHECK_NONE else 4 << (kind - 1) // 3
        self._kind = kind
        self._sum = 0
        self._hash = sha256()

    def update(self, data: bytes) -> None:
        if self._kind == CHECK_SHA256:
            self._hash.update(data)
        elif self._kind == CHECK_CRC32 or self._kind == CHECK_CRC64:
            self._sum = _checksum(self._kind >> 2, data, self._sum)

    def digest(self) -> bytes:
        if self._kind == CHECK_SHA256:
            return self._hash.digest()
        return self._sum.to_bytes(8, "little", signed=True)[:self.size]

# What each level means: the size of the dictionary as a power of two, whether the encoder is fast, how
# it finds matches, the length that is good enough, and how many places it looks at.
_LEVELS = [
    (18, 1, MF_HC3, 128, 4), (20, 1, MF_HC4, 128, 8), (21, 1, MF_HC4, 273, 24), (22, 1, MF_HC4, 273, 48),
    (22, 0, MF_BT4, 16, 0), (23, 0, MF_BT4, 32, 0), (23, 0, MF_BT4, 64, 0), (24, 0, MF_BT4, 64, 0),
    (25, 0, MF_BT4, 64, 0), (26, 0, MF_BT4, 64, 0),
]

# Where the settings of a filter are in the list for the runtime.
_PLACES = {"dict_size": 0, "mode": 1, "mf": 3, "nice_len": 4, "depth": 5, "lc": 6, "lp": 7, "pb": 8}

# The settings of a level, or none if there is no such level.
def _settings_of(preset: int) -> list[int]:
    level = preset & 31
    if level > 9 or preset & ~31 not in (0, PRESET_EXTREME):
        return []
    size, is_fast, finder, nice, depth = _LEVELS[level]
    if preset & PRESET_EXTREME:
        is_fast, finder = 0, MF_BT4
        nice, depth = (192, 0) if level in (3, 5) else (273, 512)
    return [1 << size, is_fast, 0, finder, nice, depth, 3, 0, 2]

# Which filters go over the data one after the other. The last one is the compression.
@final
class _Chain:
    def __init__(self, filters: list[dict[str, int]]) -> None:
        if len(filters) > 4:
            raise ValueError("Too many filters - liblzma supports a maximum of 4")
        self.kinds: list[int] = []
        self.settings: list[int] = []
        # The bytes before the next one, for each filter that writes differences.
        self.before: list[bytes] = []
        for spec in filters:
            if "id" not in spec:
                raise ValueError('Filter specifier must have an "id" entry')
            kind = spec["id"]
            self.kinds.append(kind)
            if kind == FILTER_LZMA1 or kind == FILTER_LZMA2:
                self._read(spec, kind)
            elif kind == FILTER_DELTA:
                distance = spec.get("dist", 1)
                if any(name not in ("id", "dist") for name in spec) or distance < 0 or distance >= 1 << 32:
                    raise ValueError("Invalid filter specifier for delta filter")
                self.before.append(bytes(distance if distance <= 256 else 0))
            else:
                RefuseLater(kind not in range(FILTER_X86, FILTER_SPARC + 1), "this filter is not supported yet")
                raise ValueError(f"Invalid filter ID: {kind}")

    def _read(self, spec: dict[str, int], kind: int) -> None:
        preset = spec.get("preset", PRESET_DEFAULT)
        settings = _settings_of(preset)
        if not settings:
            raise LZMAError(f"Invalid compression preset: {preset}")
        settings[2] = int(kind == FILTER_LZMA1)
        for name, value in spec.items():
            if name in _PLACES and 0 <= value < 1 << 32:
                # The runtime wants to know whether it is fast, and 2 is neither.
                settings[_PLACES[name]] = {MODE_FAST: 1, MODE_NORMAL: 0}.get(value, 2) if name == "mode" else value
            elif name != "id" and name != "preset":
                raise ValueError("Invalid filter specifier for LZMA filter")
        self.settings = settings

    # Whether the filters are possible in this order.
    def fits(self) -> bool:
        if not self.kinds or b"" in self.before:
            return False
        return self.kinds[-1] != FILTER_DELTA and all(kind == FILTER_DELTA for kind in self.kinds[:-1])

    # Whether the encoder can do what the settings say.
    def is_possible(self) -> bool:
        size, is_fast, _, finder, nice = self.settings[:5]
        return 4096 <= size <= 3 << 29 and is_fast < 2 and finder in _FINDERS and 2 <= nice <= 273 and self.has_bits()

    def has_bits(self) -> bool:
        letters, letter_places, places = self.settings[6:]
        return letters + letter_places <= 4 and places <= 4

    # The same three numbers as one.
    def properties(self) -> int:
        letters, letter_places, places = self.settings[6:]
        return (places * 5 + letter_places) * 9 + letters

    # Writes differences, or undoes that.
    def apply(self, data: bytes, is_back: bool) -> bytes:
        for at in reversed(range(len(self.before))) if is_back else range(len(self.before)):
            before = self.before[at]
            changed = LzmaDelta(data, before, int(is_back))
            self.before[at] = (before + (changed if is_back else data)[-len(before):])[-len(before):]
            data = changed
        return data

_FINDERS = (MF_HC3, MF_HC4, MF_BT2, MF_BT3, MF_BT4)

# A number in groups of seven bits.
def _written(number: int) -> bytes:
    groups = bytearray()
    while number > 127:
        groups.append(number & 127 | 128)
        number >>= 7
    groups.append(number)
    return bytes(groups)

# With zeros behind it, up to a multiple of four bytes, and a checksum.
def _checked(data: bytes) -> bytes:
    data += bytes(-len(data) % 4)
    return data + binascii.crc32(data).to_bytes(4, "little")

# The size of a dictionary has at most two bits that are set. This is the first one that is large
# enough, as a number for the header.
def _size_number(size: int) -> int:
    number = 0
    while _size_of(number) < size:
        number += 1
    return number

def _size_of(number: int) -> int:
    return 0xFFFFFFFF if number == 40 else (2 | number & 1) << number // 2 + 11

@final
class LZMACompressor(_Packer):
    __module__ = "_lzma"

    def __init__(
        self, format: int = FORMAT_XZ, check: int = -1, preset: int | None = None,
        filters: list[dict[str, int]] | None = None,
    ) -> None:
        if preset is not None and filters is not None:
            raise ValueError("Cannot specify both preset and filter chain")
        level = PRESET_DEFAULT if preset is None else preset
        if level < 0:
            raise ValueError("Cannot convert negative int")
        if level >= 1 << 32:
            raise OverflowError("Python int too large for C uint32_t")
        if format != FORMAT_XZ and check != -1 and check != CHECK_NONE:
            raise ValueError("Integrity checks are only supported by FORMAT_XZ")
        if not FORMAT_XZ <= format <= FORMAT_RAW:
            raise ValueError(f"Invalid container format: {format}")
        if format == FORMAT_RAW and filters is None:
            raise ValueError("Must specify filters for FORMAT_RAW")
        chain = _Chain([] if filters is None else filters)
        last = FILTER_LZMA2 if format == FORMAT_XZ else FILTER_LZMA1
        if filters is None:
            chain.kinds.append(last)
            chain.settings = _settings_of(level)
            if not chain.settings:
                raise LZMAError(f"Invalid compression preset: {level}" if format == FORMAT_ALONE else _ODD)
            chain.settings[2] = int(last == FILTER_LZMA1)
        elif format == FORMAT_ALONE and chain.kinds != [FILTER_LZMA1]:
            raise ValueError("Invalid filter chain for FORMAT_ALONE - must be a single LZMA1 filter")
        if format == FORMAT_XZ:
            check = CHECK_CRC64 if check == -1 else check
            if not chain.kinds or not 0 <= check <= CHECK_ID_MAX or FILTER_LZMA1 in chain.kinds:
                raise LZMAError("Internal error")
        elif not chain.kinds:
            raise LZMAError("Internal error")
        if not chain.fits() or not chain.is_possible():
            raise LZMAError(_ODD)
        if format == FORMAT_XZ and not is_check_supported(check):
            raise LZMAError("Unsupported integrity check")
        self._format = format
        self._chain = chain
        self._kind = max(check, CHECK_NONE)
        self._check = _Check(self._kind)
        self._state = bytearray()
        self._expected = -1
        self._packed = 0
        self._unpacked = 0
        # How large the header of the block is, which is only there if there is data.
        self._header = 0
        self._is_new = True
        self._is_done = False

    def compress(self, data: bytes | bytearray, /) -> bytes:
        if self._is_done:
            raise ValueError("Compressor has been flushed")
        return self._go_on(bytes(data), False)

    def flush(self) -> bytes:
        if self._is_done:
            raise ValueError("Repeated call to flush()")
        return self._go_on(b"", True)

    def _go_on(self, data: bytes, is_last: bool) -> bytes:
        self._is_done = is_last
        parts: list[bytes] = []
        is_xz = self._format == FORMAT_XZ
        if self._is_new:
            self._is_new = False
            parts.append(self._start())
        if is_xz and data and self._header == 0:
            header = self._block_start()
            self._header = len(header)
            parts.append(header)
        if data or is_last and (not is_xz or self._header > 0):
            settings = self._chain.settings
            if not self._state:
                self._state = bytearray(LzmaSize(settings, self._expected))
            if is_xz:
                self._check.update(data)
            self._unpacked += len(data)
            packed = LzmaWrite(self._state, settings, self._chain.apply(data, False), self._expected, int(is_last))
            self._packed += len(packed)
            parts.append(packed)
        if is_last:
            self._state = bytearray()
            if is_xz:
                parts.append(self._end())
        return b"".join(parts)

    def _start(self) -> bytes:
        if self._format == FORMAT_XZ:
            flags = bytes([0, self._kind])
            return _MAGIC + flags + binascii.crc32(flags).to_bytes(4, "little")
        if self._format == FORMAT_RAW:
            return b""
        size = _size_of(_size_number(self._chain.settings[0]))
        return bytes([self._chain.properties()]) + size.to_bytes(4, "little") + b"\xff" * 8

    def _block_start(self) -> bytes:
        header = bytearray([0, len(self._chain.kinds) - 1])
        for before in self._chain.before:
            header.extend([FILTER_DELTA, 1, len(before) - 1])
        header.extend([FILTER_LZMA2, 1, _size_number(self._chain.settings[0])])
        header[0] = (len(header) + 3) // 4
        return _checked(bytes(header))

    # The end of the block, the sizes of all blocks, and where these start.
    def _end(self) -> bytes:
        index = b"\0\0"
        end = b""
        if self._header > 0:
            size = self._header + self._packed + self._check.size
            index = b"\0\1" + _written(size) + _written(self._unpacked)
            end = bytes(-self._packed % 4) + self._check.digest()
        index = _checked(index)
        foot = (len(index) // 4 - 1).to_bytes(4, "little") + bytes([0, self._kind])
        return end + index + binascii.crc32(foot).to_bytes(4, "little") + foot + b"YZ"

_HEAD, _FIRST, _BARE, _BLOCK, _CHUNK, _PLAIN, _CODED, _PADDING, _SUM, _INDEX, _FOOT, _STREAM, _DONE = range(13)

def _are_properties(value: int) -> bool:
    return value <= 224 and value % 9 + value // 9 % 5 <= 4

# How the runtime stops, see `End` there.
_FULL, _CUT, _MARK, _WRONG = range(4)

@final
class LZMADecompressor(_Unpacker):
    __module__ = "_lzma"

    def __init__(
        self, format: int = 0, memlimit: int | None = None, filters: list[dict[str, int]] | None = None
    ) -> None:
        if memlimit is not None:
            if format == FORMAT_RAW:
                raise ValueError("Cannot specify memory limit with FORMAT_RAW")
            if memlimit < 0:
                raise ValueError("Cannot convert negative int")
            if memlimit >= 1 << 64:
                raise OverflowError("Python int too large for C uint64_t")
        if format == FORMAT_RAW and filters is None:
            raise ValueError("Must specify filters for FORMAT_RAW")
        if format != FORMAT_RAW and filters is not None:
            raise ValueError("Cannot specify filters except with FORMAT_RAW")
        if not 0 <= format <= 3:
            raise ValueError(f"Invalid container format: {format}")
        super().__init__()
        self._format = format
        self._state = _FIRST if format == FORMAT_ALONE else _HEAD
        self._limit = 1 << 62 if memlimit is None else memlimit
        self._chain = _Chain([] if filters is None else filters)
        self._input = bytearray()
        self._at = 0
        # For the runtime: the next places in the input and in the output, how many bytes are known, what
        # is left of a match, the range and the code, the size of the dictionary, and new properties.
        self._now = [0, 0, 0, 0, 0, 0, 4096, -1]
        self._memory = bytearray()
        self._properties = 0
        self._parts: list[bytes] = []
        # How many bytes the caller still takes.
        self._room = 0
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
        self._sum = _Check(CHECK_NONE)
        self._problem = ""
        # Whether only the last byte of the older format is missing.
        self._is_ending = False
        self.check = CHECK_NONE if format == FORMAT_ALONE or format == FORMAT_RAW else CHECK_UNKNOWN
        if format == FORMAT_RAW:
            if not self._chain.kinds:
                raise LZMAError("Internal error")
            is_older = self._chain.kinds[-1] == FILTER_LZMA1
            if not self._chain.fits() or is_older and not self._chain.has_bits():
                raise LZMAError(_ODD)
            self._now[6] = max(self._chain.settings[0], 4096)
            if is_older:
                self._now[7] = self._chain.properties()
            self._state = _BARE if is_older else _CHUNK

    def decompress(self, data: bytes | bytearray, max_length: int = -1) -> bytes:
        if self.eof:
            raise EOFError("Already at end of stream")
        self._input.extend(bytes(data))
        self._room = 1 << 62 if max_length < 0 else max_length
        while self._problem == "" and self._step():
            pass
        if self._problem != "":
            raise LZMAError(self._problem)
        done = b"".join(self._parts)
        self._parts = []
        self.eof = self._state == _DONE
        if self.eof:
            self.unused_data = bytes(self._input[self._at:])
            self._input = bytearray()
            self._memory = bytearray()
            self.needs_input = False
            return done
        # Everything that is left belongs to a part that isn't complete, unless there is no room.
        self.needs_input = len(done) != max_length
        if self._at > 0:
            del self._input[:self._at]
            self._start -= self._at
            self._at = 0
        return done

    # Decodes up to so many bytes. The input ends at `end`.
    def _run(self, count: int, end: int, may_end: bool) -> int:
        self._make_room(count)
        now = self._now
        start = now[1]
        now[0] = self._at
        result = LzmaRead(now, self._memory, self._input, end, start + count, int(may_end))
        self._at = now[0]
        if now[1] > start:
            first = LzmaHead()
            self._give(bytes(self._memory[first + start:first + now[1]]))
        return result

    # Makes sure that there is memory for so many bytes, and a few more.
    def _make_room(self, count: int) -> None:
        now, first = self._now, LzmaHead()
        size = now[6]
        if now[1] > size + (size >> 1) + 65536:
            del self._memory[first:first + now[1] - size]
            now[1] = size
        missing = first + now[1] + count + 32 - len(self._memory)
        if missing > 0:
            self._memory.extend(bytes(missing))

    def _give(self, data: bytes) -> None:
        if self._chain.before:
            data = self._chain.apply(data, True)
        self._sum.update(data)
        self._unpacked += len(data)
        self._room -= len(data)
        self._parts.append(data)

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
            count = min(self._left, len(self._input) - self._at, self._room)
            if count > 0:
                self._make_room(count)
                now, part = self._now, self._take(count)
                place = LzmaHead() + now[1]
                self._memory[place:place + count] = part
                now[1] += count
                now[2] += count
                self._give(part)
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
            self._state = _SUM
            return True
        if state == _SUM:
            return self._read_check()
        if state == _INDEX:
            return self._read_index()
        if state == _FOOT:
            return self._read_foot()
        if state == _FIRST:
            return self._read_first()
        return state == _BARE and self._read_start()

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
        self._chain.before = []
        for left in reversed(range((flags & 3) + 1)):
            kind, count = self._read_number(end), self._read_number(end)
            if kind < 0 or count < 0 or self._at + count > end:
                return self._fail(_BROKEN)
            RefuseLater(not FILTER_X86 <= kind <= 11, "this filter is not supported yet")
            if kind != (FILTER_DELTA if left > 0 else FILTER_LZMA2) or count != 1:
                return self._fail(_ODD)
            value = self._take(1)[0]
            if left > 0:
                self._chain.before.append(bytes(value + 1))
            elif value > 40:
                return self._fail(_ODD)
            else:
                self._now[6] = _size_of(value)
        if any(self._input[self._at:end]):
            return self._fail(_ODD)
        if self._now[6] + 66168 > self._limit:
            return self._fail(_TOO_MUCH)
        self._at = end + 4
        self._start = self._at
        self._size = size
        self._unpacked = 0
        self._sum = _Check(self.check)
        self._needs_properties = True
        self._needs_reset = True
        self._state = _CHUNK
        return True

    def _read_chunk(self) -> bool:
        if not self._has(1):
            return False
        kind = self._input[self._at]
        if kind == 0:
            self._at += 1
            if self._format == FORMAT_RAW:
                self._state = _DONE
                return False
            self._packed = self._at - self._start
            packed, unpacked = self._given
            if packed >= 0 and packed != self._packed or unpacked >= 0 and unpacked != self._unpacked:
                return self._fail(_BROKEN)
            self._state = _PADDING
            return True
        is_new = kind == 1 or kind >= 0xE0
        if 2 < kind < 128 or self._needs_reset and not is_new:
            return self._fail(_BROKEN)
        if self._needs_properties and 128 <= kind < 0xC0:
            return self._fail(_BROKEN)
        size = 3 if kind < 128 else 6 if kind >= 0xC0 else 5
        if not self._has(size):
            return False
        head = self._take(size)
        if is_new:
            self._now[2] = 0
            self._needs_reset = False
            self._needs_properties = True
        if kind < 128:
            self._left = int.from_bytes(head[1:3], "big") + 1
            self._state = _PLAIN
            return True
        self._left = ((kind & 31) << 16) + int.from_bytes(head[1:3], "big") + 1
        self._after = int.from_bytes(head[3:5], "big") + 1
        if kind >= 0xC0:
            if not _are_properties(head[5]):
                return self._fail(_BROKEN)
            self._properties = head[5]
            self._needs_properties = False
        if kind >= 0xA0:
            self._now[7] = self._properties
        # The numbers at the start are read with the first symbols.
        self._total = -1
        self._state = _CODED
        return True

    # The first five bytes of the data.
    def _begin(self) -> bool:
        head = self._take(5)
        self._now[4] = 0xFFFFFFFF
        self._now[5] = int.from_bytes(head[1:], "big")
        return head[0] == 0

    # Whether the next byte is there, if one is needed.
    def _has_next(self, end: int) -> bool:
        return self._now[4] >= 0x1000000 or self._at < end

    # Whether the code is what it has to be at the end.
    def _is_finished(self) -> bool:
        now = self._now
        if now[4] < 0x1000000:
            now[4] <<= 8
            now[5] = (now[5] << 8 | self._take(1)[0]) & 0xFFFFFFFF
        return now[5] == 0

    def _decode(self) -> bool:
        if self._total < 0:
            if self._after < 5:
                return self._fail(_BROKEN)
            if not self._has(5):
                return False
            if not self._begin():
                return self._fail(_BROKEN)
            self._after -= 5
            self._total = 0
        is_whole = self._has(self._after)
        start = self._at
        end = start + self._after if is_whole else len(self._input)
        before = self._room
        result = self._run(min(self._left, before), end, False)
        self._left -= before - self._room
        is_done = self._left == 0 and result == _FULL and self._has_next(end)
        if is_done and not self._is_finished():
            return self._fail(_BROKEN)
        self._after -= self._at - start
        # A chunk has to end with its last symbol, and the other way around.
        if result >= _MARK or result == _CUT and is_whole or is_done and (self._after > 0 or self._now[3] > 0):
            return self._fail(_BROKEN)
        if not is_done:
            return self._fail(_BROKEN) if is_whole and self._left == 0 else False
        self._state = _CHUNK
        return True

    def _read_check(self) -> bool:
        size = self._sum.size
        if not self._has(size):
            return False
        given = self._take(size)
        # Other kinds can't be checked.
        if is_check_supported(self.check) and given != self._sum.digest():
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
        if self._has(1) and not _are_properties(self._input[self._at]):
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
        self._now[6] = max(size, 4096)
        self._now[7] = head[0]
        if self._now[6] + 65984 > self._limit:
            return self._fail(_TOO_MUCH)
        self._total = -1 if is_unknown else total
        return self._read_start()

    def _read_start(self) -> bool:
        if not self._has(5):
            return False
        if not self._begin():
            return self._fail(_BROKEN)
        self._state = _STREAM
        return True

    def _decode_all(self) -> bool:
        end = len(self._input)
        result = _MARK if self._is_ending else _FULL
        while result == _FULL and self._total != 0:
            before = self._room
            count = min(before, 262144)
            if self._total > 0:
                count = min(count, self._total)
            result = self._run(count, end, self._total < 0)
            if self._total > 0:
                self._total -= count if result == _FULL else before - self._room
            if self._room == 0:
                break
        if self._total == 0 and result == _FULL:
            if self._now[3] > 0:
                return self._fail(_BROKEN)
            if not self._has_next(end):
                return False
            if self._is_finished():
                self._state = _DONE
                return False
            # The mark for the end can be there too.
            result = self._run(1, end, False)
            if result == _FULL:
                return self._fail(_BROKEN)
        if result == _WRONG or result == _MARK and self._total > 0:
            return self._fail(_BROKEN)
        if result != _MARK:
            return False
        self._is_ending = not self._has_next(end)
        if self._is_ending:
            return False
        if not self._is_finished():
            return self._fail(_BROKEN)
        self._state = _DONE
        return False

def compress(
    data: bytes | bytearray, format: int = FORMAT_XZ, check: int = -1, preset: int | None = None,
    filters: list[dict[str, int]] | None = None,
) -> bytes:
    writer = LZMACompressor(format, check, preset, filters)
    writer._expected = len(data)
    return writer._go_on(bytes(data), True)

def decompress(
    data: bytes | bytearray, format: int = 0, memlimit: int | None = None, filters: list[dict[str, int]] | None = None
) -> bytes:
    left = bytes(data)
    parts: list[bytes] = []
    while True:
        reader = LZMADecompressor(format, memlimit, filters)
        try:
            part = reader.decompress(left)
        except LZMAError:
            # What follows can be something else.
            if parts:
                break
            raise
        parts.append(part)
        if not reader.eof:
            raise LZMAError("Compressed data ended before the end-of-stream marker was reached")
        left = reader.unused_data
        if not left:
            break
    return b"".join(parts)

class LZMAFile(_PackedFile):
    def __init__(
        self, filename: StrPath | BufferedIOBase | None = None, mode: str = "r", *, format: int | None = None,
        check: int = -1, preset: int | None = None, filters: list[dict[str, int]] | None = None,
    ) -> None:
        self._is_ready = False
        writer: LZMACompressor | None = None
        if mode in ("r", "rb"):
            if check != -1:
                raise ValueError("Cannot specify an integrity check when opening a file for reading")
            if preset is not None:
                raise ValueError("Cannot specify a preset compression level when opening a file for reading")
        elif mode in ("w", "wb", "a", "ab", "x", "xb"):
            writer = LZMACompressor(FORMAT_XZ if format is None else format, check, preset, filters)
        else:
            raise ValueError(f"Invalid mode: {mode!r}")
        if filename is None:
            raise TypeError("filename must be a str, bytes, file or PathLike object")
        self._format = FORMAT_AUTO if format is None else format
        self._filters = filters
        super().__init__(filename, mode.replace("b", ""), writer)

    def __enter__(self) -> LZMAFile:
        self._check()
        return self

    def _new_reader(self) -> _Unpacker:
        return LZMADecompressor(self._format, None, self._filters) if self._is_reading else _Unpacker()

    def _begin(self, data: bytes) -> bytes | None:
        try:
            return self._reader.decompress(data, 131072)
        except LZMAError:
            return None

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
