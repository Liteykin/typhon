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
    return a == b

def compare_digest[B: (bytes, bytearray)](a: B, b: B) -> bool:
    return a == b
