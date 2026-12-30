# Hashes that only somebody with the key can make.
import hashlib
from hashlib import _Digest, _copied
from secrets import compare_digest
from typing import Callable, final

def ObjectTwin[T](x: T) -> T: ...

# Tables for `bytes.translate`, and the size that a hash has before somebody chooses one.
trans_36 = bytes([byte ^ 0x36 for byte in range(256)])
trans_5C = bytes([byte ^ 0x5C for byte in range(256)])
digest_size: int | None = None

# The hashes inside and outside, which have seen the key.
def _with_key(key: bytes | bytearray, make: Callable[[bytes], _Digest], name: str = "") -> tuple[_Digest, _Digest]:
    inner, outer = make(b""), make(b"")
    if inner.digest_size == 0:
        raise ValueError(f"unsupported hash algorithm {name or inner.name}")
    data = bytes(key)
    if len(data) > inner.block_size:
        whole = make(data)
        data = whole.digest()
    data = data.ljust(inner.block_size, b"\0")
    inner.update(data.translate(trans_36))
    outer.update(data.translate(trans_5C))
    return inner, outer

# More names than `hashlib.new` knows are possible here.
def _by_name(key: bytes | bytearray, name: str) -> tuple[_Digest, _Digest]:
    known = name
    if name.lower().startswith(("sha3_", "blake2b", "blake2s")) and hashlib._kind(name) < 0:
        known = name.lower().removesuffix("_32")
        if known not in hashlib.algorithms_guaranteed:
            known = name
    return _with_key(key, lambda data: hashlib.new(known, data), name)

@final
class HMAC:
    blocksize: int = 64

    def __init__(self, key: bytes | bytearray, msg: bytes | bytearray | None,
                 digestmod: Callable[[bytes], _Digest]) -> None:
        self._inner, self._outer = _with_key(key, digestmod)
        if msg is not None:
            self._inner.update(msg)

    def __init__(self, key: bytes | bytearray, *, digestmod: Callable[[bytes], _Digest]) -> None:
        self._inner, self._outer = _with_key(key, digestmod)

    def __init__(self, key: bytes | bytearray, msg: bytes | bytearray | None = None, digestmod: str = "") -> None:
        if not digestmod:
            raise TypeError("Missing required argument 'digestmod'.")
        self._inner, self._outer = _by_name(key, digestmod)
        if msg is not None:
            self._inner.update(msg)

    @property
    def name(self) -> str:
        return "hmac-" + self._inner.name

    @property
    def block_size(self) -> int:
        return self._inner.block_size

    @property
    def digest_size(self) -> int:
        return self._inner.digest_size

    def update(self, msg: bytes | bytearray) -> None:
        self._inner.update(msg)

    def copy(self) -> HMAC:
        new = ObjectTwin(self)
        new._inner = _copied(self._inner)
        return new

    def digest(self) -> bytes:
        outer = _copied(self._outer)
        outer.update(self._inner.digest())
        return outer.digest()

    def hexdigest(self) -> str:
        return self.digest().hex()

def new(key: bytes | bytearray, msg: bytes | bytearray | None, digestmod: Callable[[bytes], _Digest]) -> HMAC:
    return HMAC(key, msg, digestmod)

def new(key: bytes | bytearray, *, digestmod: Callable[[bytes], _Digest]) -> HMAC:
    return HMAC(key, None, digestmod)

def new(key: bytes | bytearray, msg: bytes | bytearray | None = None, digestmod: str = "") -> HMAC:
    return HMAC(key, msg, digestmod)

def digest(key: bytes | bytearray, msg: bytes | bytearray, digest: Callable[[bytes], _Digest]) -> bytes:
    return HMAC(key, msg, digest).digest()

def digest(key: bytes | bytearray, msg: bytes | bytearray, digest: str) -> bytes:
    inner, outer = _by_name(key, digest)
    inner.update(msg)
    outer.update(inner.digest())
    return outer.digest()
