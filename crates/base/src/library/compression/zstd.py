# Later: train_dict finalize_dict
# The format of `zstd`: what is around the blocks. The runtime writes and reads the blocks themselves.
# Everybody can read what this writes, but its bytes aren't those of the C library.
from builtins.streams import _PackedFile, _Packer, _Unpacker
from enum import IntEnum
from io import BufferedIOBase, TextIOBase, _text_over
from typing import Literal, StrPath, final

def RefuseLater(allowed: bool, text: str) -> None: ...

def BytesTaken(data: bytearray, /) -> bytes: ...

def ZstdSize(settings: list[int]) -> int: ...

def ZstdStart(state: bytearray, tables: bytes) -> int: ...

def ZstdRead(state: bytearray, data: bytes, start: int, end: int, at: int, most: int) -> int: ...

def ZstdSum(state: bytearray, data: bytes) -> int: ...

def ZstdLearn(state: bytearray, settings: list[int], data: bytes, repeats: list[int]) -> None: ...

def ZstdWrite(state: bytearray, settings: list[int], data: bytes, mode: int) -> bytes: ...

def ZstdPackedSum(state: bytearray) -> int: ...

COMPRESSION_LEVEL_DEFAULT = 3
zstd_version_info = (1, 6, 0)
zstd_version = "1.6.0"

class ZstdError(Exception): pass

class Strategy(IntEnum):
    fast = 1
    dfast = 2
    greedy = 3
    lazy = 4
    lazy2 = 5
    btlazy2 = 6
    btopt = 7
    btultra = 8
    btultra2 = 9

class CompressionParameter(IntEnum):
    compression_level = 100
    window_log = 101
    hash_log = 102
    chain_log = 103
    search_log = 104
    min_match = 105
    target_length = 106
    strategy = 107
    enable_long_distance_matching = 160
    ldm_hash_log = 161
    ldm_min_match = 162
    ldm_bucket_size_log = 163
    ldm_hash_rate_log = 164
    content_size_flag = 200
    checksum_flag = 201
    dict_id_flag = 202
    nb_workers = 400
    job_size = 401
    overlap_log = 402

    def bounds(self) -> tuple[int, int]:
        return _BOUNDS[int(self)][1]

class DecompressionParameter(IntEnum):
    window_log_max = 100

    def bounds(self) -> tuple[int, int]:
        return 10, 31

_LEVEL, _WINDOW, _HASH, _CHAIN, _SEARCH, _MATCH, _TARGET, _STRATEGY = range(100, 108)
_FAR, _SIZE_FLAG, _SUM_FLAG, _ID_FLAG = 160, 200, 201, 202
_BOUNDS: dict[int, tuple[str, tuple[int, int]]] = {
    _LEVEL: ("compression_level", (-131072, 22)),
    _WINDOW: ("window_log", (10, 31)),
    _HASH: ("hash_log", (6, 30)),
    _CHAIN: ("chain_log", (6, 30)),
    _SEARCH: ("search_log", (1, 30)),
    _MATCH: ("min_match", (3, 7)),
    _TARGET: ("target_length", (0, 131072)),
    _STRATEGY: ("strategy", (1, 9)),
    _FAR: ("enable_long_distance_matching", (0, 2)),
    161: ("ldm_hash_log", (6, 30)),
    162: ("ldm_min_match", (4, 4096)),
    163: ("ldm_bucket_size_log", (1, 8)),
    164: ("ldm_hash_rate_log", (0, 25)),
    _SIZE_FLAG: ("content_size_flag", (0, 1)),
    _SUM_FLAG: ("checksum_flag", (0, 1)),
    _ID_FLAG: ("dict_id_flag", (0, 1)),
    400: ("nb_workers", (0, 256)),
    401: ("job_size", (0, 1 << 30)),
    402: ("overlap_log", (0, 9)),
}
# For each level from 0 on: the bits of the window and of both tables, how many older places are tried,
# how many places later a better match may start, how many bytes a hash needs, and which length is
# enough. Without older places, the last one says whether there is a second table.
_LEVELS: tuple[tuple[int, int, int, int, int, int, int], ...] = (
    (21, 17, 16, 0, 0, 5, 1),
    (19, 14, 13, 0, 0, 7, 0),
    (20, 16, 15, 0, 0, 6, 0),
    (21, 17, 16, 0, 0, 5, 1),
    (21, 18, 18, 0, 0, 5, 1),
    (21, 19, 18, 8, 0, 5, 32),
    (21, 19, 18, 8, 1, 5, 48),
    (21, 20, 19, 16, 1, 5, 64),
    (21, 20, 19, 16, 2, 5, 64),
    (22, 21, 20, 16, 2, 5, 64),
    (22, 22, 21, 32, 2, 5, 64),
    (22, 22, 21, 32, 2, 5, 128),
    (22, 23, 22, 64, 2, 5, 128),
    (22, 22, 22, 64, 2, 4, 128),
    (22, 22, 23, 128, 2, 4, 128),
    (22, 23, 23, 256, 2, 4, 128),
    (22, 22, 22, 256, 2, 4, 192),
    (23, 22, 23, 256, 2, 4, 192),
    (23, 22, 23, 384, 2, 4, 256),
    (23, 22, 24, 512, 2, 4, 256),
    (25, 23, 25, 512, 2, 4, 256),
    (26, 24, 26, 768, 2, 4, 512),
    (27, 25, 27, 1024, 2, 4, 999),
)
_BLOCK = 1 << 17
# Copies write a few bytes too many.
_SPARE = 32
_MAGIC = b"\x28\xb5\x2f\xfd"
_SKIPPED = b"\x2a\x4d\x18"

type _Options = dict[CompressionParameter, int] | dict[DecompressionParameter, int] | dict[int, int] | None

# The options as numbers.
def _numbers(options: _Options, is_packing: bool) -> dict[int, int]:
    if options is None:
        return {}
    keys: list[int] = []
    for key in options:
        if is_packing and isinstance(key, DecompressionParameter):
            raise TypeError("compression options dictionary key must not be a DecompressionParameter attribute")
        if not is_packing and isinstance(key, CompressionParameter):
            raise TypeError("decompression options dictionary key must not be a CompressionParameter attribute")
        keys.append(int(key))
    # The three kinds of dictionaries have only their last item in common.
    rest = options.copy()
    values = [rest.popitem()[1] for _ in keys]
    for number in keys + values:
        _check_int(number)
    return dict(zip(keys, reversed(values)))

def _check_int(value: int) -> None:
    if not -0x80000000 <= value <= 0x7FFFFFFF:
        raise OverflowError("Python int too large to convert to C int")

# How much work packing is, and what goes around the data.
@final
class _Plan:
    def __init__(self, level: int | None, options: _Options) -> None:
        if level is not None:
            if options is not None:
                raise TypeError("Only one of level or options should be used.")
            if not -0x80000000 <= level <= 0x7FFFFFFF:
                raise ValueError("illegal compression level; the valid range is [-131072, 22]")
            self._check_level(level)
        self.flags = {_SIZE_FLAG: 1, _SUM_FLAG: 0, _ID_FLAG: 1}
        given: dict[int, int] = {}
        for key, value in _numbers(options, True).items():
            if key == _LEVEL:
                self._check_level(value)
                level = value
                continue
            name, (low, high) = _BOUNDS.get(key, ("", (0, 0)))
            if not name:
                raise ValueError(f"invalid compression parameter 'unknown parameter (key {key})'")
            if key in self.flags:
                self.flags[key] = int(value != 0)
                continue
            # The last ones are about threads, and nobody checks them where there are none.
            if value == 0 or key >= 400:
                continue
            if not low <= value <= high:
                raise ValueError(f"compression parameter '{name}' received an illegal value {value}; "
                                 f"the valid range is [{low}, {high}]")
            RefuseLater(key != _FAR or value != 1, "`enable_long_distance_matching` is not supported yet")
            given[key] = value
        level = level or 0
        window, hashes, links, depth, later, size, nice = _LEVELS[max(level, 1) if level else 0]
        if level < 0:
            later = -level
        if _STRATEGY in given:
            kind = given[_STRATEGY]
            depth, nice = (0, kind - 1) if kind < 3 else (depth or 8, nice if depth else 32)
            later = later if level < 0 and kind < 3 else 0 if kind < 4 else 1 if kind == 4 else 2
        if _SEARCH in given and depth:
            depth = 1 << min(given[_SEARCH], 16)
        if _TARGET in given and depth:
            nice = max(given[_TARGET], 4)
        self.window = given.get(_WINDOW, window)
        self._rest = [given.get(_HASH, hashes), given.get(_CHAIN, links), depth, later, given.get(_MATCH, size), nice]

    def _check_level(self, level: int) -> None:
        if not -131072 <= level <= 22:
            raise ValueError(f"illegal compression level {level}; the valid range is [-131072, 22]")

    # The numbers for the runtime. Small data needs no large tables.
    def settings(self, size: int | None) -> list[int]:
        window = self.window
        if size is not None:
            window = min(window, max((size - 1).bit_length(), 10))
        RefuseLater(window <= 27, "a `window_log` above 27 is not supported yet")
        hashes, links, depth, later, bytes, nice = self._rest
        return [1 << window, min(hashes, window + 1), min(links, window), depth, later, bytes, nice]

_BAD_DICT = "zstd_dict argument should be a ZstdDict object."

@final
class ZstdDict:

    def __init__(self, dict_content: bytes | bytearray, /, *, is_raw: bool = False) -> None:
        self.dict_content = bytes(dict_content)
        if len(self.dict_content) < 8:
            raise ValueError("Zstandard dictionary content too short (must have at least eight bytes)")
        # Those that aren't raw have tables in front of their content.
        self._has_tables = self.dict_content[:4] == b"\x37\xa4\x30\xec"
        self.dict_id = int.from_bytes(self.dict_content[4:8], "little") if self._has_tables else 0
        if not is_raw and self.dict_id == 0:
            raise ValueError("invalid Zstandard dictionary")

    def __len__(self) -> int:
        return len(self.dict_content)

    def __repr__(self) -> str:
        return f"<ZstdDict dict_id={self.dict_id} dict_size={len(self)}>"

    @property
    def as_digested_dict(self) -> tuple[ZstdDict, int]:
        return self, 0

    @property
    def as_undigested_dict(self) -> tuple[ZstdDict, int]:
        return self, 1

    @property
    def as_prefix(self) -> tuple[ZstdDict, int]:
        return self, 2

    # Prepares unpacking, and returns where the content starts, or -1 if the tables are wrong.
    def _start(self, state: bytearray, is_prefix: bool) -> int:
        if not self._has_tables or is_prefix:
            return ZstdStart(state, b"")
        size = ZstdStart(state, self.dict_content[8:])
        return size if size < 0 else size + 8

    # The last distances in the tables.
    def _repeats(self, start: int) -> list[int]:
        if start == 0:
            return [1, 4, 8]
        content = self.dict_content
        return [int.from_bytes(content[at:at + 4], "little") for at in range(start - 12, start, 4)]

# Which dictionary it is, and whether only its content counts.
def _dict_of(given: ZstdDict | tuple[ZstdDict, int] | None) -> tuple[ZstdDict | None, bool]:
    if not isinstance(given, tuple):
        return given, False
    if not 0 <= given[1] <= 2:
        raise TypeError(_BAD_DICT)
    return given[0], given[1] == 2

@final
class ZstdCompressor(_Packer):
    CONTINUE = 0
    FLUSH_BLOCK = 1
    FLUSH_FRAME = 2

    def __init__(self, level: int | None = None, options: _Options = None,
                 zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None) -> None:
        self._plan = _Plan(level, options)
        self._dict, self._is_prefix = _dict_of(zstd_dict)
        self._dict_start = 0
        if self._dict is not None:
            self._dict_start = self._dict._start(bytearray(ZstdSize([])), self._is_prefix)
        self.last_mode = 2
        self._size: int | None = None
        self._done = 0
        self._settings: list[int] = []
        self._state = bytearray()
        # The head of a frame, until its first block comes.
        self._head = b""

    def set_pledged_input_size(self, size: int | None, /) -> None:
        if size is not None and not 0 <= size < 18446744073709551614:
            raise ValueError("size argument should be a positive int less than 18446744073709551614")
        if self.last_mode != 2:
            raise ValueError("set_pledged_input_size() method must be called when last_mode == FLUSH_FRAME")
        self._size = size

    def compress(self, data: bytes | bytearray, /, mode: int = 0) -> bytes:
        if not 0 <= mode <= 2:
            raise ValueError("mode argument wrong value, it should be one of ZstdCompressor.CONTINUE, "
                             "ZstdCompressor.FLUSH_BLOCK, ZstdCompressor.FLUSH_FRAME.")
        return self._go_on(data if isinstance(data, bytes) else bytes(data), mode)

    def flush(self, /, mode: int = 2) -> bytes:
        if not 1 <= mode <= 2:
            raise ValueError("mode argument wrong value, it should be ZstdCompressor.FLUSH_FRAME or "
                             "ZstdCompressor.FLUSH_BLOCK.")
        return self._go_on(b"", mode)

    def _go_on(self, data: bytes, mode: int) -> bytes:
        if self.last_mode == 2:
            if mode == 2:
                self._size = len(data)
            self._head = self._begin()
        self._done += len(data)
        size, self.last_mode = self._size, mode
        if size is not None and (self._done > size or mode == 2 and self._done < size):
            self.last_mode, self._size = 2, None
            raise ZstdError("Unable to compress Zstandard data: Src size is incorrect")
        packed = ZstdWrite(self._state, self._settings, data, mode)
        if mode == 2:
            self._size = None
            if self._plan.flags[_SUM_FLAG]:
                packed += ZstdPackedSum(self._state).to_bytes(4, "little")
        if packed:
            packed, self._head = self._head + packed, b""
        return packed

    # Starts a frame, and returns its head.
    def _begin(self) -> bytes:
        size, known, flags = self._size, self._dict, self._plan.flags
        if self._dict_start < 0:
            raise ZstdError("Unable to compress Zstandard data: Dictionary is corrupted")
        self._done = 0
        # The matches can go back into the dictionary, too.
        self._settings = self._plan.settings(None if size is None else size + (0 if known is None else len(known)))
        self._state = bytearray(ZstdSize(self._settings))
        if known is not None:
            ZstdLearn(self._state, self._settings, known.dict_content[self._dict_start:],
                      known._repeats(self._dict_start))
        window = self._settings[0]
        is_known = size is not None and flags[_SIZE_FLAG] == 1
        size = size or 0
        is_single = is_known and size <= window
        kind = (size >= 256) + (size >= 65536 + 256) + (size >= 0xFFFFFFFF) if is_known else 0
        number = known.dict_id if known is not None and flags[_ID_FLAG] and not self._is_prefix else 0
        number_kind = (number > 0) + (number >= 256) + (number >= 65536)
        head = bytearray(_MAGIC)
        head.append(number_kind | flags[_SUM_FLAG] << 2 | int(is_single) << 5 | kind << 6)
        if not is_single:
            head.append(window.bit_length() - 11 << 3)
        head += number.to_bytes((0, 1, 2, 4)[number_kind], "little")
        if is_known:
            head += (size - 256 if kind == 1 else size).to_bytes((int(is_single), 2, 4, 8)[kind], "little")
        return bytes(head)

# What the head of a frame says.
@final
class _Head:
    def __init__(self) -> None:
        self.length = 0
        self.window = 0
        self.size = -1
        self.dict_id = 0
        self.has_sum = False
        # Data that isn't for this format, and how much of it follows.
        self.skipped = -1

    # Returns what is wrong, or that the data ends too early.
    def read(self, data: bytes, at: int) -> str | None:
        first = data[at:at + 4]
        if len(first) == 4 and first[1:] == _SKIPPED and first[0] >> 4 == 5:
            if len(data) - at < 8:
                return _SHORT
            self.length = 8
            self.size = 0
            self.dict_id = first[0] & 15
            self.skipped = int.from_bytes(data[at + 4:at + 8], "little")
            return None
        if not _MAGIC.startswith(first) and not (first[0] >> 4 == 5 and _SKIPPED.startswith(first[1:])):
            return "Unknown frame descriptor"
        if len(data) - at < 5:
            return _SHORT
        flags = data[at + 4]
        is_single = flags & 32 != 0
        number_size = (0, 1, 2, 4)[flags & 3]
        size_size = (int(is_single), 2, 4, 8)[flags >> 6]
        self.length = 5 + int(not is_single) + number_size + size_size
        if len(data) - at < self.length:
            return _SHORT
        if flags & 8:
            return "Unsupported frame parameter"
        at += 5
        if not is_single:
            bits = 10 + (data[at] >> 3)
            if bits > 31:
                return _TOO_MUCH
            self.window = (1 << bits) + (1 << bits - 3) * (data[at] & 7)
            at += 1
        self.dict_id = int.from_bytes(data[at:at + number_size], "little")
        at += number_size
        if size_size:
            self.size = int.from_bytes(data[at:at + size_size], "little") + (256 if size_size == 2 else 0)
        if is_single:
            self.window = self.size
        self.has_sum = flags & 4 != 0
        return None

_SHORT = ""
_TOO_MUCH = "Frame requires too much memory for decoding"
_BROKEN = "Data corruption detected"
_WRONG = ("", _BROKEN, "Destination buffer is too small", "Dictionary is corrupted")
_AT_HEAD, _AT_BLOCK, _AT_SUM, _AT_SKIPPED, _AT_END = range(5)

@final
class ZstdDecompressor(_Unpacker):

    def __init__(self, zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None,
                 options: _Options = None) -> None:
        super().__init__()
        self._most = (1 << 27) + 1
        for key, value in _numbers(options, False).items():
            if key != 100:
                raise ValueError(f"invalid decompression parameter 'unknown parameter (key {key})'")
            if value and not 10 <= value <= 31:
                raise ValueError(f"decompression parameter 'window_log_max' received an illegal value {value}; "
                                 "the valid range is [10, 31]")
            self._most = (1 << (value or 27)) + 1
        self._dict, self._is_prefix = _dict_of(zstd_dict)
        self._head = _Head()
        self._base = ZstdSize([])
        self._memory = bytearray()
        self._window = 0
        self._reset()
        if self._dict is not None and not self._is_prefix:
            if self._dict._start(bytearray(self._base), False) < 0:
                raise ZstdError("Failed to create a ZSTD_DDict instance from Zstandard dictionary content.")

    def _reset(self) -> None:
        self._data = b""
        self._from = 0
        self._stage = _AT_HEAD
        # The memory has the last data, which is ready up to `_ready` and given out up to `_given`.
        self._ready = 0
        self._given = 0
        self._total = 0
        self._sum = 0
        self.eof = False
        self.needs_input = True

    def decompress(self, data: bytes | bytearray, max_length: int = -1) -> bytes:
        if self.eof:
            raise EOFError("Already at the end of a Zstandard frame.")
        self._data = self._data[self._from:] + (data if isinstance(data, bytes) else bytes(data))
        self._from = 0
        parts: list[bytes] = []
        left = max_length
        while True:
            count = self._ready - self._given
            if count and left:
                count = min(count, left) if left > 0 else count
                start = self._base + self._given
                parts.append(BytesTaken(self._memory[start:start + count]))
                self._given += count
                left -= count if left > 0 else 0
            if self._given < self._ready or self._stage == _AT_END:
                break
            wrong = self._step()
            if wrong is None:
                continue
            if wrong == _SHORT:
                break
            self._reset()
            raise ZstdError("Unable to decompress Zstandard data: " + wrong)
        self.eof = self._stage == _AT_END and self._given == self._ready
        if self.eof:
            self.unused_data = self._data[self._from:]
        is_waiting = self._given == self._ready and self._stage != _AT_END
        self.needs_input = is_waiting and left != 0
        return parts[0] if len(parts) == 1 else b"".join(parts)

    # Reads the next part of the frame. Returns what is wrong, or that the data ends too early.
    def _step(self) -> str | None:
        data, at, head = self._data, self._from, self._head
        left = len(data) - at
        if self._stage == _AT_HEAD:
            if left == 0:
                return _SHORT
            self._head = head = _Head()
            wrong = head.read(data, at)
            if wrong is not None:
                return wrong
            self._from += head.length
            return self._begin(head)
        if self._stage == _AT_SKIPPED:
            count = min(left, head.skipped)
            head.skipped -= count
            self._from += count
            if head.skipped > 0:
                return _SHORT
            self._stage = _AT_END
            return None
        if self._stage == _AT_SUM:
            if left < 4:
                return _SHORT
            self._from += 4
            self._stage = _AT_END
            is_right = int.from_bytes(data[at:at + 4], "little") == self._sum
            return None if is_right else "Restored data doesn't match checksum"
        if left < 3:
            return _SHORT
        number = data[at] | data[at + 1] << 8 | data[at + 2] << 16
        kind, count, most = number >> 1 & 3, number >> 3, min(head.window, _BLOCK)
        if kind == 3 or count > most:
            return _BROKEN
        size = 1 if kind == 1 else count
        if left < 3 + size:
            return _SHORT
        at += 3
        self._from = at + size
        self._make_room(most)
        start = self._base + self._ready
        if kind == 2:
            count = ZstdRead(self._memory, data, at, at + size, self._ready, most)
            if count < 0:
                return _WRONG[-count]
        else:
            self._memory[start:start + count] = data[at:at + count] if kind == 0 else data[at:at + 1] * count
        self._ready += count
        self._total += count
        if head.has_sum:
            self._sum = ZstdSum(self._memory, BytesTaken(self._memory[start:start + count]))
        if number & 1:
            self._stage = _AT_SUM if head.has_sum else _AT_END
            if head.size not in (-1, self._total):
                return _BROKEN
        return None

    def _begin(self, head: _Head) -> str | None:
        if head.skipped >= 0:
            self._stage = _AT_SKIPPED
            return None
        if max(head.window, 1024) > self._most:
            return _TOO_MUCH
        known = self._dict
        if head.dict_id != 0 and head.dict_id != (known.dict_id if known is not None else 0):
            return "Dictionary mismatch"
        self._memory = bytearray(self._base)
        content = b""
        if known is None:
            ZstdStart(self._memory, b"")
        else:
            content = known.dict_content[known._start(self._memory, self._is_prefix):]
        self._memory += content
        self._ready = self._given = len(content)
        self._window = max(head.window, len(content))
        self._stage = _AT_BLOCK
        return None

    # Makes sure that a block fits behind the data that matches can still go back to.
    def _make_room(self, count: int) -> None:
        memory, base, window = self._memory, self._base, self._window
        has = len(memory) - base
        if self._ready + count + _SPARE <= has:
            return
        if self._ready > window + 2 * _BLOCK:
            memory[base:base + window] = memory[base + self._ready - window:base + self._ready]
            self._ready = self._given = window
            return
        memory += bytes(min(max(2 * has, count + _SPARE), window + 4 * _BLOCK) + count + _SPARE)

def compress(data: bytes | bytearray, level: int | None = None, options: _Options = None,
             zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None) -> bytes:
    return ZstdCompressor(level, options, zstd_dict).compress(data, 2)

def decompress(data: bytes | bytearray, zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None,
               options: _Options = None) -> bytes:
    left = bytes(data)
    results: list[bytes] = []
    while True:
        reader = ZstdDecompressor(zstd_dict, options)
        results.append(reader.decompress(left))
        if not reader.eof:
            raise ZstdError("Compressed data ended before the end-of-stream marker was reached")
        left = reader.unused_data
        if not left:
            return b"".join(results)

@final
class FrameInfo:

    def __init__(self, decompressed_size: int | None, dictionary_id: int) -> None:
        self.decompressed_size = decompressed_size
        self.dictionary_id = dictionary_id

    def __repr__(self) -> str:
        return f"FrameInfo(decompressed_size={self.decompressed_size}, dictionary_id={self.dictionary_id})"

def get_frame_info(frame_buffer: bytes | bytearray) -> FrameInfo:
    head = _Head()
    if not frame_buffer or head.read(bytes(frame_buffer[:18]), 0) is not None:
        raise ZstdError("Error when getting information from the header of a Zstandard frame. Ensure the frame_buffer "
                        "argument starts from the beginning of a frame, and its length is not less than the frame "
                        "header (6~18 bytes).")
    return FrameInfo(None if head.size < 0 else head.size, head.dict_id)

def get_frame_size(frame_buffer: bytes | bytearray) -> int:
    data, head = bytes(frame_buffer), _Head()
    wrong = head.read(data, 0) if data else _SHORT
    at = head.length
    if wrong is None and head.skipped >= 0:
        at += head.skipped
        wrong = None if at <= len(data) else _SHORT
    while wrong is None and head.skipped < 0:
        number = int.from_bytes(data[at:at + 3], "little")
        if number >> 1 & 3 == 3:
            wrong = _BROKEN
        at += 3 + (1 if number >> 1 & 3 == 1 else number >> 3)
        if at > len(data):
            wrong = _SHORT
        if number & 1:
            at += 4 if head.has_sum else 0
            if at > len(data):
                wrong = _SHORT
            break
    if wrong is not None:
        raise ZstdError("Error when finding the compressed size of a Zstandard frame. Ensure the frame_buffer "
                        "argument starts from the beginning of a frame, and its length is not less than this complete "
                        f"frame. Zstd error message: {wrong or 'Src size is incorrect'}.")
    return at

class ZstdFile(_PackedFile):
    FLUSH_BLOCK = 1
    FLUSH_FRAME = 2

    def __init__(self, file: StrPath | BufferedIOBase, /, mode: str = "r", *, level: int | None = None,
                 options: _Options = None,
                 zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None) -> None:
        self._is_ready = False
        self._packer: ZstdCompressor | None = None
        self._dict = zstd_dict
        self._options: _Options = None
        if mode in ("r", "rb"):
            if level is not None:
                raise TypeError("level is illegal in read mode")
            self._options = options
        elif mode in ("w", "wb", "a", "ab", "x", "xb"):
            self._packer = ZstdCompressor(level, options, zstd_dict)
        else:
            raise ValueError(f"Invalid mode: {mode!r}")
        super().__init__(file, mode.replace("b", ""), self._packer)

    def __enter__(self) -> ZstdFile:
        self._check()
        return self

    def _new_reader(self) -> _Unpacker:
        return ZstdDecompressor(self._dict, self._options) if self._packer is None else _Unpacker()

    # One can choose whether only the block ends, which is what happens without a choice.
    def flush(self, mode: int = 1) -> None:
        packer = self._packer
        if packer is None:
            return
        self._check()
        if not 1 <= mode <= 2:
            raise ValueError("Invalid mode argument, expected either ZstdFile.FLUSH_FRAME or ZstdFile.FLUSH_BLOCK")
        if packer.last_mode != mode:
            self._file.write(packer.flush(mode))
            self._file.flush()

def open(file: StrPath | BufferedIOBase, /, mode: Literal["rt", "wt", "at", "xt", "tr", "tw", "ta", "tx"], *,
         level: int | None = None, options: _Options = None,
         zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None, encoding: str | None = None,
         errors: str | None = None, newline: str | None = None) -> TextIOBase:
    packed = ZstdFile(file, mode.replace("t", ""), level=level, options=options, zstd_dict=zstd_dict)
    return _text_over(packed, packed.name, encoding, errors, newline)

def open(file: StrPath | BufferedIOBase, /, mode: str = "rb", *, level: int | None = None,
         options: _Options = None, zstd_dict: ZstdDict | tuple[ZstdDict, int] | None = None,
         encoding: str | None = None, errors: str | None = None, newline: str | None = None) -> ZstdFile:
    if "t" in mode:
        if "b" in mode:
            raise ValueError(f"Invalid mode: {mode.replace('t', '')!r}")
        RefuseLater(False, "a mode for text that is only known while the program runs is not supported yet")
    for name, value in (("encoding", encoding), ("errors", errors), ("newline", newline)):
        if value is not None:
            raise ValueError(f'Argument "{name}" not supported in binary mode')
    return ZstdFile(file, mode, level=level, options=options, zstd_dict=zstd_dict)
