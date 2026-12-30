# Hashes that only somebody with the key can make.
import hashlib
from hashlib import HASH
from secrets import compare_digest
from typing import Callable, final

# Tables for `bytes.translate`, and the size that a hash has before somebody chooses one.
trans_36 = bytes([byte ^ 0x36 for byte in range(256)])
trans_5C = bytes([byte ^ 0x5C for byte in range(256)])
digest_size: int | None = None

@final
class HMAC:
    def __init__(self, inner: HASH, outer: HASH) -> None:
        self._inner = inner
        self._outer = outer

    @property
    def name(self) -> str:
        return "hmac-" + self._inner.name

    @property
    def digest_size(self) -> int:
        return self._inner.digest_size

    @property
    def block_size(self) -> int:
        return self._inner.block_size

    def update(self, msg: bytes | bytearray) -> None:
        self._inner.update(msg)

    def copy(self) -> HMAC:
        return HMAC(self._inner.copy(), self._outer.copy())

    def digest(self) -> bytes:
        outer = self._outer.copy()
        outer.update(self._inner.digest())
        return outer.digest()

    def hexdigest(self) -> str:
        return self.digest().hex()

def _with_key(key: bytes | bytearray, make: Callable[[bytes], HASH]) -> HMAC:
    inner, outer = make(b""), make(b"")
    data = bytes(key)
    if len(data) > inner.block_size:
        data = make(data).digest()
    data = data.ljust(inner.block_size, b"\0")
    inner.update(data.translate(trans_36))
    outer.update(data.translate(trans_5C))
    return HMAC(inner, outer)

def new(key: bytes | bytearray, msg: bytes | bytearray | None, digestmod: Callable[[bytes], HASH]) -> HMAC:
    made = _with_key(key, digestmod)
    if msg is not None:
        made.update(msg)
    return made

def new(key: bytes | bytearray, *, digestmod: Callable[[bytes], HASH]) -> HMAC:
    return _with_key(key, digestmod)

def new(key: bytes | bytearray, msg: bytes | bytearray | None = None, digestmod: str = "") -> HMAC:
    if not digestmod:
        raise TypeError("Missing required argument 'digestmod'.")
    return new(key, msg, lambda data: hashlib.new(digestmod, data))

def digest(key: bytes | bytearray, msg: bytes | bytearray, digest: Callable[[bytes], HASH]) -> bytes:
    return new(key, msg, digest).digest()

def digest(key: bytes | bytearray, msg: bytes | bytearray, digest: str) -> bytes:
    return new(key, msg, digest).digest()
