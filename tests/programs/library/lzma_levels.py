"""`lzma` packs with every format, level and check, and unpacks it again."""
import lzma

SHORT = b"The quick brown fox jumps over the lazy dog. " * 40
MIXED = bytes([(at * at // 7 + at // 13) & 255 for at in range(5000)]) + SHORT + bytes(3000)

for data in (b"", b"a", SHORT, MIXED):
    for preset in (0, 3, 6, 9, 2 | lzma.PRESET_EXTREME):
        packed = lzma.compress(data, preset=preset)
        print(len(data), preset, len(packed) < len(data) // 4 + 80, lzma.decompress(packed) == data)
    alone = lzma.compress(data, format=lzma.FORMAT_ALONE)
    print(alone[:5].hex(), lzma.decompress(alone) == data == lzma.decompress(alone, lzma.FORMAT_ALONE))
    for check in (lzma.CHECK_NONE, lzma.CHECK_CRC32, lzma.CHECK_CRC64, lzma.CHECK_SHA256):
        packed = lzma.compress(data, check=check)
        reader = lzma.LZMADecompressor()
        assert reader.decompress(packed + b"more") == data
        print(check, reader.check, reader.eof, reader.needs_input, reader.unused_data, packed[:12].hex())
