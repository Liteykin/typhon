# Later: algorithms_available algorithms_guaranteed blake2b blake2s pbkdf2_hmac scrypt sha3_224 sha3_256 sha3_384 sha3_512 shake_128 shake_256
from io import BufferedIOBase
from typing import final

def DigestTake[B: (bytes, bytearray)](kind: int, to: bytearray, data: B, is_new: int) -> None: ...
def DigestEnd(kind: int, of: bytearray) -> bytes: ...

# The places here are the numbers that the runtime has for them.
_NAMES: tuple[str, ...] = ("md5", "sha1", "sha224", "sha256", "sha384", "sha512")
_SIZES: tuple[int, ...] = (16, 20, 28, 32, 48, 64)

@final
class HASH:
    __module__ = "_hashlib"

    def __init__(self, kind: int, data: bytes | bytearray) -> None:
        self._kind = kind
        self._state = bytearray(200)
        DigestTake(kind, self._state, b"", 1)
        self.update(data)

    @property
    def name(self) -> str:
        return _NAMES[self._kind]

    @property
    def digest_size(self) -> int:
        return _SIZES[self._kind]

    @property
    def block_size(self) -> int:
        return 128 if self._kind >= 4 else 64

    def update(self, data: bytes | bytearray, /) -> None:
        if isinstance(data, bytes):
            DigestTake(self._kind, self._state, data, 0)
        else:
            DigestTake(self._kind, self._state, data, 0)

    def digest(self) -> bytes:
        return DigestEnd(self._kind, self._state)

    def hexdigest(self) -> str:
        return DigestEnd(self._kind, self._state).hex()

    def copy(self) -> "HASH":
        new = HASH(self._kind, b"")
        new._state = self._state.copy()
        return new

def md5(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(0, data)

def sha1(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(1, data)

def sha224(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(2, data)

def sha256(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(3, data)

def sha384(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(4, data)

def sha512(data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    return HASH(5, data)

def new(name: str, data: bytes | bytearray = b"", *, usedforsecurity: bool = True) -> HASH:
    known = name.lower().replace("-", "")
    if known not in _NAMES:
        raise ValueError(f"unsupported hash algorithm {name}")
    return HASH(_NAMES.index(known), data)

def file_digest(fileobj: BufferedIOBase, digest: str, /) -> HASH:
    found = new(digest)
    while data := fileobj.read(262144):
        found.update(data)
    return found
