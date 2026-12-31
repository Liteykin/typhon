"""Rare arguments of hashes and keys: limits, names, and what is wrong first."""
import hashlib
import hmac
import itertools
import secrets
from binascii import hexlify



def text_of(error: Exception) -> str:
    # What starts like this comes from OpenSSL, whose versions have other texts.
    return "[...]" if str(error).startswith("[") else str(error)


def key_of(name: str, rounds: int, size: int | None) -> str:
    try:
        return hashlib.pbkdf2_hmac(name, b"p", b"s", rounds, size).hex()[:16]
    except (ValueError, OverflowError) as error:
        return f"{type(error).__name__} {text_of(error)}"


for name, rounds, size in (
    ("sha1", 1 << 31, None), ("sha1", 1, 1 << 31), ("sha1", 1 << 31, 0), ("SHA3_256", 1, None), ("Sha1", 1, None),
    ("sha1", 1, 40), ("sha256", 1000, 70), ("sha512", 1000, 70), ("sha1", 1 << 63, 0), ("sha1", 1, 1 << 63),
    ("sha1", -1 << 80, None), ("sha1", 0, 1 << 63),
):  # fmt: skip
    print(name, rounds, size, key_of(name, rounds, size))
# Only some versions of OpenSSL can do this.
key_of("shake_128", 1, None)
key_of("SHAKE256", 1, 16)

for n, r, p in ((65536, 1, 1), (32768, 1, 1), (1 << 32, 2, 1), (65536, 0, 1), (4, 1, 1), (2, 1 << 32, 1),
                (2, 1, 1 << 62), (1 << 64, -1, 1), (3, -1, 1 << 64), (3, 1, 1 << 64)):
    try:
        print(n, r, p, hashlib.scrypt(b"", salt=b"", n=n, r=r, p=p).hex()[:16])
    except (ValueError, OverflowError) as error:
        print(n, r, p, type(error).__name__, text_of(error))
for most, size in ((1 << 63, 0), (0, 1 << 63), (-1, 1 << 40), (1 << 31, 1), (0, 0)):
    try:
        print(most, size, hashlib.scrypt(b"", salt=b"", n=2, r=1, p=1, maxmem=most, dklen=size).hex()[:16])
    except (ValueError, OverflowError) as error:
        print(most, size, type(error).__name__, error)

for name in ("SHA3_256", "Sha3_512", "sha3-256", "SHAKE256", "Shake_128", "shake_256", "blake2s_33", "nope", "Blake2c"):
    try:
        print(hmac.new(b"k", b"m", name).name, hmac.digest(b"k", b"m", name).hex()[:16])
    except ValueError as error:
        print(text_of(error))
# Not every CPython has these.
for name, start in (("BLAKE2s", "998d5d39acad301f"), ("blake2B_32", "cfb0a92a74f0b600"),
                    ("BLAKE2S_32", "998d5d39acad301f")):
    try:
        print(name, hmac.digest(b"k", b"m", name).hex().startswith(start))
    except ValueError:
        print(name, True)

print(hmac.compare_digest(b"a", bytearray(b"a")), secrets.compare_digest(b"abc", b"abd"),
      hmac.compare_digest(b"abc", b"ab"), hmac.compare_digest("", ""), hmac.compare_digest("ab", "ab"),
      hmac.compare_digest("ab", "abc"), hmac.compare_digest(b"", b"x"), hmac.compare_digest(memoryview(b"xyz"), b"xyz"))
for left, right in (("ä", "ä"), ("a", "ä"), ("ä", "a")):
    try:
        print(hmac.compare_digest(left, right))
    except TypeError as error:
        print(error)

wrong = [("digest_size", 65), ("fanout", 256), ("depth", 0), ("leaf_size", 1 << 33), ("leaf_size", -1),
         ("leaf_size", 1 << 64), ("node_offset", -1), ("node_offset", 1 << 64), ("node_depth", 256), ("inner_size", 65),
         ("digest_size", 1 << 31), ("fanout", 1 << 40), ("depth", -(1 << 40)), ("node_depth", 1 << 31),
         ("inner_size", 1 << 31), ("node_offset", 1 << 48)]
for one, other in itertools.combinations(wrong, 2):
    if one[0] == other[0]:
        continue
    given = {"digest_size": 64, "fanout": 1, "depth": 1, "leaf_size": 0, "node_offset": 0, "node_depth": 0,
             "inner_size": 0}
    given.update([one, other])
    for key, salt in ((b"", b""), (b"x" * 65, b"x" * 17)):
        try:
            print(hashlib.blake2b(b"x", digest_size=given["digest_size"], fanout=given["fanout"], depth=given["depth"],
                                  key=key, leaf_size=given["leaf_size"], node_offset=given["node_offset"], salt=salt,
                                  node_depth=given["node_depth"], inner_size=given["inner_size"]).hexdigest()[:16])
        except (ValueError, OverflowError) as error:
            print(one[0], other[0], type(error).__name__, error)

print(hashlib.sha256(data=b"abc").hexdigest()[:16], hashlib.md5(data=bytearray(b"abc"),
                                                                usedforsecurity=False).hexdigest()[:16])
for text in ("zz\xff", "ab\xffzz", "ab z", "a", "\xff", "ab\u1234", "zz", "0 0"):
    try:
        print(bytes.fromhex(text))
    except ValueError as error:
        print(error)
    try:
        print(bytearray.fromhex(text))
    except ValueError as error:
        print(error)
for data in (bytearray(b"abcdef"), bytearray()):
    for count in (0, 3, 7, -9):
        with memoryview(data) as view:
            try:
                print(data.take_bytes(count))
            except (BufferError, IndexError) as error:
                print(type(error).__name__, error)
            try:
                print(data.take_bytes())
            except BufferError as error:
                print(error)
            print(bytes(view), len(data))
    print(data.take_bytes(), data)
for sep in ("ä", ":", "\x7f"):
    print(hexlify(b"abc", sep), hexlify(b"abcde", sep, 2), hexlify(b"abcde", sep, -2),
          hexlify(b"ab", sep.encode("latin-1")))
for sep in ("ab", "", "\u1234"):
    try:
        print(hexlify(b"ab", sep))
    except ValueError as error:
        print(error)
for size in (1 << 62, (1 << 62) + 1):
    try:
        print(len(hashlib.shake_128(b"a").digest(size)))
    except MemoryError as error:
        print("MemoryError", error)
