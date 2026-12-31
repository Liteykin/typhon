# Later: md5(string) sha1(string) sha224(string) sha256(string) sha384(string) sha512(string) sha3_224(string) sha3_256(string) sha3_384(string) sha3_512(string) shake_128(string) shake_256(string) blake2b(string) blake2s(string) new(string)
# The functions of the runtime, with the names and the errors of Python.
from io import BufferedIOBase
from typing import Callable, ClassVar, Literal, final

def ObjectTwin[T](x: T) -> T: ...
def DigestStart(kind: int, to: bytearray, parameters: bytes) -> None: ...
def DigestMd5(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestSha1(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestSha256(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestSha512(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestSha3(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestBlake2b(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestBlake2s(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestRipemd160(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestSm3(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def DigestMd5Sha1(kind: int, state: bytearray, data: bytes, result: bytearray) -> None: ...
def BytesTaken(data: bytearray) -> bytes: ...
def DigestStretch[P: (bytes, bytearray), S: (bytes, bytearray)](
    kind: int, sized: int, password: P, salt: S, rounds: int, size: int
) -> bytes: ...
def DigestFill[P: (bytes, bytearray), S: (bytes, bytearray)](
    password: P, salt: S, count: int, blocks: int, parallel: int, size: int
) -> bytes: ...

def SysPlatform() -> str: ...

# The places here are the numbers that the runtime has for them.
_NAMES: tuple[str, ...] = (
    "md5", "sha1", "sha224", "sha256", "sha384", "sha512", "sha3_224", "sha3_256", "sha3_384", "sha3_512", "shake_128",
    "shake_256", "blake2b", "blake2s", "sha512_224", "sha512_256", "ripemd160", "sm3",
    "md5-sha1"
)
# The sizes of the results, where a program decides about zeros, and those of the blocks.
_SIZES: tuple[int, ...] = (16, 20, 28, 32, 48, 64, 28, 32, 48, 64, 0, 0, 64, 32, 28, 32, 20, 32, 36)
_BLOCKS: tuple[int, ...] = (64, 64, 64, 64, 128, 128, 144, 136, 104, 72, 168, 136, 128, 64, 128, 128, 64, 64, 64)
# The names that OpenSSL has for them, in small letters.
_OTHERS: dict[str, int] = {
    "md5": 0, "ssl3-md5": 0, "sha-1": 1, "sha1": 1, "ssl3-sha1": 1, "sha-224": 2, "sha2-224": 2, "sha224": 2,
    "sha-256": 3, "sha2-256": 3, "sha256": 3, "sha-384": 4, "sha2-384": 4, "sha384": 4, "sha-512": 5, "sha2-512": 5,
    "sha512": 5, "sha3-224": 6, "sha3-256": 7, "sha3-384": 8, "sha3-512": 9, "shake-128": 10, "shake128": 10,
    "shake-256": 11, "shake256": 11, "blake2b-512": 12, "blake2b512": 12, "blake2s-256": 13, "blake2s256": 13,
    "sha-512/224": 14, "sha2-512/224": 14, "sha512-224": 14, "sha512_224": 14, "sha-512/256": 15, "sha2-512/256":
    15, "sha512-256": 15, "sha512_256": 15, "ripemd": 16, "ripemd-160": 16, "ripemd160": 16, "rmd160": 16, "sm3": 17,
    "md5-sha1": 18
}

# The largest `int` of C.
_MOST = 2147483647
# The numbers from here on don't fit into a `long` of C.
_LONG = 1 << (31 if SysPlatform() == "win32" else 63)

algorithms_guaranteed: set[str] = set(_NAMES[:14])
algorithms_available: set[str] = set(_NAMES)

class UnsupportedDigestmodError(ValueError):
    __module__ = "_hashlib"

# One function for each algorithm, so that a program only has those that it uses. It adds data to a state, or writes
# the result for both if there is a place for it.
def _md5(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestMd5(kind, state, data, result)

def _sha1(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestSha1(kind, state, data, result)

def _sha256(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestSha256(kind, state, data, result)

def _sha512(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestSha512(kind, state, data, result)

def _sha3(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestSha3(kind, state, data, result)

def _blake2b(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestBlake2b(kind, state, data, result)

def _blake2s(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestBlake2s(kind, state, data, result)

def _ripemd160(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestRipemd160(kind, state, data, result)

def _sm3(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestSm3(kind, state, data, result)

def _md5_sha1(kind: int, state: bytearray, data: bytes, result: bytearray) -> None:
    DigestMd5Sha1(kind, state, data, result)

_NOTHING = bytearray()

# What all of them have.
class _Digest:
    def __init__(self, kind: int, run: Callable[[int, bytearray, bytes, bytearray], None], size: int,
                 parameters: bytes) -> None:
        self._kind = kind
        self._run = run
        self._size = size
        self._state = bytearray(208)
        DigestStart(kind, self._state, parameters)

    @property
    def name(self) -> str:
        return _NAMES[self._kind]

    @property
    def digest_size(self) -> int:
        return self._size

    @property
    def block_size(self) -> int:
        return _BLOCKS[self._kind]

    def update(self, data: bytes | bytearray, /) -> None:
        if isinstance(data, bytes):
            self._run(self._kind, self._state, data, _NOTHING)
        else:
            # Copies of this size don't leave the cache.
            for at in range(0, len(data), 65536):
                self._run(self._kind, self._state, BytesTaken(data[at:at + 65536]), _NOTHING)

    def _result(self, size: int) -> bytes:
        result = bytearray(b"\0") * size
        self._run(self._kind, self._state, b"", result)
        return BytesTaken(result)

    def digest(self) -> bytes:
        if self._size == 0:
            raise TypeError("digest() missing required argument 'length' (pos 1)")
        return self._result(self._size)

    def hexdigest(self) -> str:
        if self._size == 0:
            raise TypeError("hexdigest() missing required argument 'length' (pos 1)")
        return self._result(self._size).hex()

def _copied[D: _Digest](digest: D) -> D:
    new = ObjectTwin(digest)
    new._state = digest._state.copy()
    return new

@final
class HASH(_Digest):
    __module__ = "_hashlib"

    def __init__(self, kind: int, run: Callable[[int, bytearray, bytes, bytearray], None], size: int,
                 data: bytes | bytearray) -> None:
        super().__init__(kind, run, size, bytes([size, 0, 1, 1]) if 12 <= kind <= 13 else b"")
        self.update(data)

    def copy(self) -> HASH:
        return _copied(self)

    def __repr__(self) -> str:
        return f"<{self.name} _hashlib.HASH object @ {id(self):#x}>"

# SHAKE, whose results have any size.
@final
class HASHXOF:
    __module__ = "_hashlib"
    digest_size: int = 0

    def __init__(self, inner: HASH) -> None:
        self._inner = inner
        self.name = inner.name
        self.block_size = inner.block_size

    def update(self, data: bytes | bytearray, /) -> None:
        self._inner.update(data)

    def digest(self, length: int) -> bytes:
        if length < 0:
            raise ValueError("length cannot be negative")
        return self._inner._result(length)

    def hexdigest(self, length: int) -> str:
        return self.digest(length).hex()

    def copy(self) -> HASHXOF:
        return HASHXOF(self._inner.copy())

    def __repr__(self) -> str:
        return f"<{self.name} _hashlib.HASHXOF object @ {id(self):#x}>"

def _check_int(value: int) -> None:
    if not ~_MOST <= value <= _MOST:
        raise OverflowError("Python int too large to convert to C int")

def _check_long(value: int) -> None:
    if not -_LONG <= value < _LONG:
        raise OverflowError("Python int too large to convert to C long")

def _check_unsigned(value: int, end: int = 2 * _LONG, kind: str = "long") -> None:
    if value < 0:
        raise ValueError("Cannot convert negative int")
    if value >= end:
        raise OverflowError(f"Python int too large for C unsigned {kind}")

def _check_byte(name: str, value: int, low: int, high: int) -> None:
    if not low <= value <= high:
        raise ValueError(f"'{name}' must be between {low} and {high}")

def _check_length(name: str, value: bytes, most: int) -> None:
    if len(value) > most:
        raise ValueError(f"maximum {name} length is {most} bytes, got {len(value)}")

# The parameters of BLAKE2 as the block that is mixed into its start.
def _blake2(name: str, most: int, size: int, key: bytes, salt: bytes, person: bytes, fanout: int, depth: int,
            leaf_size: int, node_offset: int, node_depth: int, inner_size: int) -> bytes:
    for number in (size, fanout, depth):
        _check_int(number)
    _check_unsigned(leaf_size)
    _check_unsigned(node_offset, 1 << 64, "long long")
    _check_int(node_depth)
    _check_int(inner_size)
    if not 1 <= size <= most:
        raise ValueError(f"digest_size for {name} must be between 1 and {most} bytes, got {size}")
    _check_length("key", key, most)
    _check_length("salt", salt, most // 4)
    _check_length("person", person, most // 4)
    _check_byte("fanout", fanout, 0, 255)
    _check_byte("depth", depth, 1, 255)
    _check_byte("node_depth", node_depth, 0, 255)
    _check_byte("inner_size", inner_size, 0, most)
    if leaf_size >= 1 << 32:
        raise OverflowError("'leaf_size' is too large")
    if most == 32 and node_offset >= 1 << 48:
        raise OverflowError("'node_offset' is too large")
    block = bytes([size, len(key), fanout, depth]) + leaf_size.to_bytes(4, "little")
    block += node_offset.to_bytes(8 if most == 64 else 6, "little") + bytes([node_depth, inner_size])
    block += bytes(14 if most == 64 else 0)
    return block + salt.ljust(most // 4, b"\0") + person.ljust(most // 4, b"\0")

@final
class blake2b(_Digest):
    __module__ = "_blake2"
    SALT_SIZE: ClassVar[int] = 16
    PERSON_SIZE: ClassVar[int] = 16
    MAX_KEY_SIZE: ClassVar[int] = 64
    MAX_DIGEST_SIZE: ClassVar[int] = 64

    def __init__(self, data: bytes | bytearray = b"", /, *, digest_size: int = 64, key: bytes = b"",
                 salt: bytes = b"", person: bytes = b"", fanout: int = 1, depth: int = 1, leaf_size: int = 0,
                 node_offset: int = 0, node_depth: int = 0, inner_size: int = 0, last_node: bool = False,
                 usedforsecurity: bool = True) -> None:
        super().__init__(12, _blake2b, digest_size, _blake2(
            "blake2b", 64, digest_size, key, salt, person, fanout, depth, leaf_size, node_offset, node_depth, inner_size
        ))
        self._state[207] = 1 if last_node else 0
        if key:
            self.update(key.ljust(128, b"\0"))
        self.update(data)

    def copy(self) -> blake2b:
        return _copied(self)

@final
class blake2s(_Digest):
    __module__ = "_blake2"
    SALT_SIZE: ClassVar[int] = 8
    PERSON_SIZE: ClassVar[int] = 8
    MAX_KEY_SIZE: ClassVar[int] = 32
    MAX_DIGEST_SIZE: ClassVar[int] = 32

    def __init__(self, data: bytes | bytearray = b"", /, *, digest_size: int = 32, key: bytes = b"",
                 salt: bytes = b"", person: bytes = b"", fanout: int = 1, depth: int = 1, leaf_size: int = 0,
                 node_offset: int = 0, node_depth: int = 0, inner_size: int = 0, last_node: bool = False,
                 usedforsecurity: bool = True) -> None:
        super().__init__(13, _blake2s, digest_size, _blake2(
            "blake2s", 32, digest_size, key, salt, person, fanout, depth, leaf_size, node_offset, node_depth, inner_size
        ))
        self._state[207] = 1 if last_node else 0
        if key:
            self.update(key.ljust(64, b"\0"))
        self.update(data)

    def copy(self) -> blake2s:
        return _copied(self)

def md5(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(0, _md5, 16, data)

def sha1(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(1, _sha1, 20, data)

def sha224(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(2, _sha256, 28, data)

def sha256(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(3, _sha256, 32, data)

def sha384(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(4, _sha512, 48, data)

def sha512(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(5, _sha512, 64, data)

def sha3_224(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(6, _sha3, 28, data)

def sha3_256(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(7, _sha3, 32, data)

def sha3_384(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(8, _sha3, 48, data)

def sha3_512(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(9, _sha3, 64, data)

def shake_128(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASHXOF:
    return HASHXOF(HASH(10, _sha3, 0, data))

def shake_256(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASHXOF:
    return HASHXOF(HASH(11, _sha3, 0, data))

# The number of a hash that somebody means by this name, or -1.
def _kind(name: str) -> int:
    return _NAMES.index(name) if name in _NAMES else _OTHERS.get(name.lower(), -1)

# In the order of their numbers.
_RUNS: list[Callable[[int, bytearray, bytes, bytearray], None]] = [
    _md5, _sha1, _sha256, _sha256, _sha512, _sha512, _sha3, _sha3, _sha3, _sha3, _sha3, _sha3, _blake2b, _blake2s,
    _sha512, _sha512, _ripemd160, _sm3, _md5_sha1
]

def new(name: Literal["shake_128"], data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASHXOF:
    return shake_128(data)

def new(name: Literal["shake_256"], data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASHXOF:
    return shake_256(data)

def new(name: Literal["blake2b"], data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> blake2b:
    return blake2b(data)

def new(name: Literal["blake2s"], data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> blake2s:
    return blake2s(data)

def new(name: str, data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    kind = _kind(name)
    if kind < 0:
        raise ValueError(f"unsupported hash algorithm {name}")
    return HASH(kind, _RUNS[kind], _SIZES[kind], data)

def _add_file[D: (HASH, HASHXOF, blake2b, blake2s)](fileobj: BufferedIOBase, found: D) -> D:
    while data := fileobj.read(262144):
        found.update(data)
    return found

def file_digest(fileobj: BufferedIOBase, digest: str, /) -> HASH:
    return _add_file(fileobj, new(digest))

def file_digest[D: (HASH, HASHXOF, blake2b, blake2s)](fileobj: BufferedIOBase, digest: Callable[[], D], /) -> D:
    return _add_file(fileobj, digest())

def pbkdf2_hmac(hash_name: str, password: bytes | bytearray, salt: bytes | bytearray, iterations: int,
                dklen: int | None = None) -> bytes:
    _check_long(iterations)
    kind = _kind(hash_name)
    if kind < 0:
        raise UnsupportedDigestmodError(f"[digital envelope routines] unsupported hash algorithm {hash_name}")
    if iterations < 1:
        raise ValueError("iteration value must be greater than 0.")
    if iterations > _MOST:
        raise OverflowError("iteration value is too great.")
    size = _SIZES[kind] if dklen is None else dklen
    _check_long(size)
    if size < 1:
        raise ValueError("key length must be greater than 0.")
    if size > _MOST:
        raise OverflowError("key length is too great.")
    if _SIZES[kind] == 0:
        raise ValueError("[Provider routines] xof digests not allowed")
    return DigestStretch(kind, _SIZES[kind], bytes(password), bytes(salt), iterations, size)

def scrypt(password: bytes | bytearray, *, salt: bytes | bytearray, n: int, r: int, p: int, maxmem: int = 0,
           dklen: int = 64) -> bytes:
    for number in (n, r, p):
        _check_unsigned(number)
    _check_long(maxmem)
    _check_long(dklen)
    if n < 2 or n & n - 1:
        raise ValueError("n must be a power of 2")
    if not 0 <= maxmem <= _MOST:
        raise ValueError(f"maxmem must be positive and at most {_MOST}")
    if not 1 <= dklen <= _MOST:
        raise ValueError(f"dklen must be at least 1 and at most {_MOST}")
    if max(r, p) >= 1 << 32:
        raise ValueError("[digital envelope routines] parameter too large")
    if r == 0 or p == 0:
        raise ValueError("invalid parameter combination for n, r, p, and maxmem")
    if r < 4 and n >= 1 << 16 * r or 128 * r * (p + n + 2) > (maxmem or 32 << 20):
        raise ValueError("[digital envelope routines] memory limit exceeded")
    return DigestFill(bytes(password), bytes(salt), n, r, p, dklen)
