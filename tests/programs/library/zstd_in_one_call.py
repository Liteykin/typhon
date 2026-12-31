"""A program that only calls `compress` and `decompress` of `compression.zstd`, and never makes an object of it."""

from compression.zstd import compress, decompress

packed = compress(b"abc" * 100)
print(len(packed) < 100, decompress(packed) == b"abc" * 100, decompress(compress(b"")))
