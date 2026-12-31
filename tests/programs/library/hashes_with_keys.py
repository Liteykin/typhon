"""`hmac`: with every hash, keys of all sizes, by name and by function."""

import hashlib
import hmac

messages = [b"", b"a", b"The quick brown fox jumps over the lazy dog", bytes(range(256)) * 3]
for key in (b"", b"key", bytes(64), bytes(range(200))):
    for name in ("md5", "sha1", "sha224", "sha256", "SHA-384", "sha512", "sha3_256", "blake2s"):
        for message in messages:
            print(name, hmac.new(key, message, name).hexdigest(), hmac.digest(key, message, name)[:4])

made = hmac.new(b"key", digestmod=hashlib.sha256)
print(made.name, made.digest_size, made.block_size)
made.update(b"one")
other = made.copy()
made.update(bytearray(b"two"))
print(made.hexdigest(), other.hexdigest(), made.digest() == hmac.new(b"key", b"onetwo", hashlib.sha256).digest())
print(hmac.compare_digest(made.hexdigest(), other.hexdigest()), hmac.compare_digest(b"a", b"a"))
print(hmac.new(bytearray(b"k"), bytearray(b"m"), "sha1").hexdigest(), hmac.digest(b"k", b"m", hashlib.md5).hex())
for wrong in ("", "nope"):
    try:
        print(hmac.new(b"k", b"m", wrong).name)
    except (TypeError, ValueError) as error:
        print(type(error).__name__, error)

strong = hmac.HMAC(b"key", b"message", hashlib.blake2b)
print(strong.name, strong.hexdigest(), hmac.HMAC(b"key", digestmod=hashlib.sha3_512).digest_size)
strong.update(memoryview(b"abcdef")[1:4])
print(strong.hexdigest(), hmac.HMAC.blocksize, hmac.digest(b"key", b"message", hashlib.blake2s).hex())
print(hmac.HMAC(b"key", None, "md5").hexdigest(), hmac.digest_size, len(hmac.trans_36), hmac.trans_5C[:3])
for wrong in ("shake_128", "nope", ""):
    try:
        print(hmac.digest(b"key", b"message", wrong))
    except ValueError as error:
        print(error)
