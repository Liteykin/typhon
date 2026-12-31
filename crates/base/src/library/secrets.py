from base64 import urlsafe_b64encode
from os import urandom
from random import SystemRandom
from typing import Sequence

DEFAULT_ENTROPY = 32
_random = SystemRandom()

def randbelow(exclusive_upper_bound: int) -> int:
    if exclusive_upper_bound <= 0:
        raise ValueError("Upper bound must be positive.")
    return _random.randrange(exclusive_upper_bound)

def randbits(k: int) -> int:
    return _random.getrandbits(k)

def choice[T](seq: Sequence[T]) -> T:
    return _random.choice(seq)

def token_bytes(nbytes: int | None = None) -> bytes:
    return urandom(DEFAULT_ENTROPY if nbytes is None else nbytes)

def token_hex(nbytes: int | None = None) -> str:
    return token_bytes(nbytes).hex()

def token_urlsafe(nbytes: int | None = None) -> str:
    return urlsafe_b64encode(token_bytes(nbytes), padded=False).decode()

def compare_digest(a: str, b: str) -> bool:
    if not (a.isascii() and b.isascii()):
        raise TypeError("comparing strings with non-ASCII characters is not supported")
    return compare_digest(a.encode(), b.encode())

# Looks at every byte, so that nobody can measure where the first difference is.
def compare_digest(a: bytes | bytearray, b: bytes | bytearray) -> bool:
    first, second = bytes(a), bytes(b)
    difference = len(first) ^ len(second)
    for one, other in zip(second if difference else first, second):
        difference |= one ^ other
    return difference == 0
