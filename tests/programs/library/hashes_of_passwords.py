"""`pbkdf2_hmac` and `scrypt`: results of all sizes, and what they refuse."""

import hashlib


def text_of(error: ValueError) -> str:
    # What starts like this comes from OpenSSL, whose versions have other texts.
    return "[...]" if str(error).startswith("[") else str(error)


names = ("md5", "sha1", "sha224", "sha256", "SHA-384", "sha512", "sha3_256", "blake2b", "blake2s")
for name in names:
    print(name, hashlib.pbkdf2_hmac(name, b"password", b"salt", 3).hex())
    print(hashlib.pbkdf2_hmac(name, bytes(200), bytearray(b"salt"), 1, 7).hex())
    print(hashlib.pbkdf2_hmac(name, bytearray(b""), b"", 2, dklen=150).hex())

print(hashlib.scrypt(b"", salt=b"", n=16, r=1, p=1, dklen=64).hex())
print(hashlib.scrypt(b"password", salt=b"NaCl", n=1024, r=8, p=16).hex())
print(hashlib.scrypt(bytearray(b"x"), salt=bytes(99), n=2, r=3, p=2, maxmem=5000, dklen=100).hex())

for n, r, p, maxmem, dklen in (
    (3, 8, 1, 0, 64), (1, 8, 1, 0, 64), (0, 8, 1, 0, 64), (-2, 8, 1, 0, 64), (2, -1, 1, 0, 64), (2, 1, -1, 0, 64),
    (2, 0, 1, 0, 64), (2, 1, 0, 0, 64), (32768, 8, 1, 0, 64), (2, 1, 1, 639, 64), (2, 1, 1, -1, 64), (2, 1, 1, 0, 0),
):  # fmt: skip
    try:
        hashlib.scrypt(b"", salt=b"", n=n, r=r, p=p, maxmem=maxmem, dklen=dklen)
    except ValueError as error:
        print(text_of(error))
print(len(hashlib.scrypt(b"", salt=b"", n=2, r=1, p=1, maxmem=640)))

for hash_name, rounds, size in (("nope", 1, 1), ("md5", 0, 1), ("md5", 1, 0)):
    try:
        hashlib.pbkdf2_hmac(hash_name, b"", b"", rounds, size)
    except ValueError as error:
        print(type(error).__name__, text_of(error))
