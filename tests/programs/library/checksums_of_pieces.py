"""Checksums of two pieces, by the checksums of both. And tables of `hmac` and numbers of other modules."""

import decimal
import hmac
import ipaddress
import os
import random
import zlib

numbers = random.Random(4)
# How many bits a size can have.
most = 63 if os.name == "posix" else 31
for _ in range(200):
    first, second = numbers.randbytes(numbers.randrange(300)), numbers.randbytes(numbers.randrange(300))
    whole = first + second
    assert zlib.crc32_combine(zlib.crc32(first), zlib.crc32(second), len(second)) == zlib.crc32(whole)
    assert zlib.adler32_combine(zlib.adler32(first), zlib.adler32(second), len(second)) == zlib.adler32(whole)
    one, other, size = numbers.randrange(2**32), numbers.randrange(2**32), numbers.randrange(1, 2 ** numbers.randrange(1, most))
    print(zlib.crc32_combine(one, other, size), zlib.adler32_combine(one, other, size))
print(zlib.crc32_combine(1, zlib.crc32(b""), 0), zlib.adler32_combine(1, 2, 0))
for size in (-1, 2**most, 2**63):
    try:
        zlib.crc32_combine(1, 2, size)
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)

print(b"key".translate(hmac.trans_36), hmac.trans_5C[-4:], len(hmac.trans_36), hmac.digest_size)
print(ipaddress.IPV4LENGTH, ipaddress.IPV6LENGTH, decimal.SPEC_VERSION)
for kind in (decimal.DivisionUndefined, decimal.DivisionImpossible, decimal.ConversionSyntax, decimal.InvalidContext):
    try:
        raise kind("why")
    except decimal.InvalidOperation as error:
        print(type(error).__name__, isinstance(error, ZeroDivisionError), error)
