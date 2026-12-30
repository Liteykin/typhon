"""`hashlib`: every function, at the lengths where a block is full, in steps and in one call."""

import hashlib
import random
import sys
from hashlib import md5, sha256

one = len(sys.argv)
data = ("abc" * one).encode()
print(sha256(data).hexdigest(), md5(data).hexdigest(), md5().hexdigest())
functions = [hashlib.md5, hashlib.sha1, hashlib.sha224, hashlib.sha256, hashlib.sha384, hashlib.sha512]
random.seed(3)
for make in functions:
    h = make(b"")
    print(h.name, h.digest_size, h.block_size, h.hexdigest())
    for size in (0, 1, 54, 55, 56, 57, 63, 64, 65, 111, 112, 113, 119, 120, 127, 128, 129, 1000):
        text = bytes([random.randrange(256) for _ in range(size)])
        h.update(text)
        print(size, make(text).hexdigest(), h.copy().hexdigest())
    print(h.digest())
h = hashlib.new("SHA256", b"a")
other = h.copy()
other.update(bytearray(b"b"))
print(h.hexdigest(), other.hexdigest(), hashlib.sha256(b"ab").digest() == other.digest())
try:
    hashlib.new("nothing")
except ValueError as e:
    print(e)
chain = hashlib.sha256()
for i in range(1000):
    chain.update(str(i).encode())
print(chain.hexdigest(), int(chain.hexdigest(), 16) % 1000, int.from_bytes(chain.digest(), "little") % 77)
