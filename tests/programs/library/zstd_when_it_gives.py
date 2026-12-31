"""When a compressor of `zstd` gives something back, and when it keeps it for later."""
from compression import zstd

for pieces in ([b""], [b"a"], [b"a", b"b" * 100], [b"x" * 200_000], [b"", b"x" * 300_000, b"y"]):
    c = zstd.ZstdCompressor()
    sizes = [len(c.compress(piece)) > 0 for piece in pieces]
    print(sizes, len(c.flush()) > 0)
c = zstd.ZstdCompressor()
print(c.compress(b"", zstd.ZstdCompressor.FLUSH_BLOCK) != b"", c.compress(b"a", zstd.ZstdCompressor.FLUSH_BLOCK) != b"")
print(c.compress(b"") != b"", c.flush() != b"")
c = zstd.ZstdCompressor()
print(c.flush(zstd.ZstdCompressor.FLUSH_BLOCK), c.flush())
c = zstd.ZstdCompressor()
print(c.compress(b"", zstd.ZstdCompressor.FLUSH_FRAME), c.flush())
