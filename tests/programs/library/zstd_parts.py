"""Frames of `zstd` that are packed and unpacked in parts."""
import base64
from compression import zstd
from compression.zstd import CompressionParameter, ZstdCompressor, ZstdDecompressor

PACKED = (
    "KLUv/QRYzAQAokYUFqC1OU3dOgn5n7tle1m70j7//7/6nzV2Lptlgw45ZT0um1thJ+HhEk/SAoDHoOkQ37lKMxBZjz3WqiyWJTz02DsvSpyEHp"
    "vu3FUC4whUWSwDGwCvAVIMMNgBaBvgZnmSGMAJeWwGJH9BHqUcc2HTwPgYDHHACgNYDwzRqGQYCJGNhx18RUGUwINPWwZ2w/NgwBEkdhUUPAUA"
    "6HRoZWFkb2dmb3hhdHRoZXRoZWF0Zm94Zm94YXR6OCAgAkIMcvYBhMN10QnY4wBJg/Ur1HgmUgWOCzQHaF3wjAvPAEQGSO4APAEMkG7AjAH+QK"
    "Mu0NrB3gyYebLP0GCAwwwV9rEsAbkAtcHKEASGwCOChQLQuCdMbpgF3ghMGuA5A+KApwfoA/DLxgs/oDu+B4AIAVIFZAZUITA/wOUF+RYA8FEQ"
    "GQhlAAAAAgD0Gu1UaDLjAAG/qOxq"
)

packed = base64.b64decode(PACKED)
whole = zstd.decompress(packed)
print(len(whole), zstd.get_frame_size(packed), len(packed), zstd.get_frame_info(packed))


def show(reader: ZstdDecompressor, part: bytes) -> None:
    print(len(part), sum(part), reader.eof, reader.needs_input, reader.unused_data)


for step in (1, 7, 100, 1000):
    reader = ZstdDecompressor()
    parts: list[bytes] = []
    for at in range(0, len(packed), step):
        parts.append(reader.decompress(packed[at:at + step]))
    print(b"".join(parts) == whole, reader.eof, reader.needs_input, sum(1 for part in parts if part))
reader = ZstdDecompressor()
show(reader, reader.decompress(packed + b"more", 100))
while not reader.eof:
    show(reader, reader.decompress(b"", 1500))
try:
    reader.decompress(b"")
except EOFError as error:
    print(error)
reader = ZstdDecompressor()
show(reader, reader.decompress(b""))
show(reader, reader.decompress(packed, 0))
show(reader, reader.decompress(b"", len(whole)))

skipped = b"\x5a\x2a\x4d\x18\x05\0\0\0abcde"
reader = ZstdDecompressor()
for part in (skipped[:3], skipped[3:9], skipped[9:12], skipped[12:] + packed):
    result = reader.decompress(part)
    print(result, reader.eof, reader.needs_input, len(reader.unused_data))
print(zstd.decompress(skipped + packed + skipped + packed) == whole * 2, zstd.get_frame_size(skipped + packed))
print(zstd.decompress(skipped), zstd.get_frame_info(skipped).decompressed_size)

for data in (b"", b"a", b"abc" * 5, b"a" * 200000, bytes(range(256)) * 600, whole * 40):
    for level in (-20, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16):
        small = zstd.compress(data, level)
        if zstd.decompress(small) != data or len(small) > len(data) + 20 or zstd.get_frame_size(small) != len(small):
            print("wrong", len(data), level)
    print(len(data), zstd.get_frame_info(zstd.compress(data)))
for level in (17, 18, 19, 20, 21, 22):
    if zstd.decompress(zstd.compress(whole + whole[::-1], level)) != whole + whole[::-1]:
        print("wrong", level)

packer = ZstdCompressor(options={CompressionParameter.checksum_flag: 1})
print(packer.last_mode, packer.CONTINUE, packer.FLUSH_BLOCK, packer.FLUSH_FRAME)
reader, back = ZstdDecompressor(), b""
for at in range(0, len(whole), 500):
    small = packer.compress(whole[at:at + 500], packer.FLUSH_BLOCK)
    back += reader.decompress(small)
    if back != whole[:at + 500]:
        print("late at", at)
print(packer.last_mode, packer.flush(packer.FLUSH_BLOCK), reader.eof)
back += reader.decompress(packer.flush())
print(packer.last_mode, back == whole, reader.eof)
small = b"".join(packer.compress(whole[at:at + 13]) for at in range(0, len(whole), 13)) + packer.flush()
print(zstd.decompress(small) == whole, len(small) < len(whole) // 5)
large = b"".join(packer.compress(whole * 9) for _ in range(12)) + packer.flush()
print(zstd.decompress(large) == whole * 108, len(large) < 5000)

for size in (0, 3, 5, None):
    packer.set_pledged_input_size(size)
    try:
        small = packer.compress(b"abc") + packer.flush()
        print(size, zstd.get_frame_info(small), zstd.decompress(small))
    except zstd.ZstdError as error:
        print(size, error, packer.last_mode)
packer.set_pledged_input_size(4)
print(zstd.decompress(packer.compress(b"abc", packer.FLUSH_FRAME)))
