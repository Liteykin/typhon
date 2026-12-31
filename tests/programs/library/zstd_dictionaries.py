"""Dictionaries of `zstd`, with and without tables, and frames that need them."""
import base64
from compression import zstd
from compression.zstd import CompressionParameter, ZstdDict

TRAINED = (
    "N6Qw7AXyUmwWEPDsHAAAALyQUiaZZGp67L333nvvHVMAAADgALaXBwAAAATAAAAAQIiDCzhoB4AEtAAMTsBQDAAwA8cAIAAAAAAAAAAAAETTjW"
    "cAAAAAAAAAAAAAAAAAAAABAAAABAAAAAgAAABzIG9kZCBhbmQgaXRzIHNxdWFyZSBpcyA0NjIyNXRoZSBudW1iZXIgMjE2IGlzIGV2ZTMxNjg0"
    "dGhlIG51bWJlciAxNzkgaXMgb2RkIGFuZCBpdHMgc3F1YXJlIGlzIDMyMDQxMjM3MTZ0aGUgbnVtYmVyIDE1NSBpcyBvZGQgYW5kIGl0cyBzcX"
    "VhcmUgaXMgMjQwMjVzIG9kZCBhbmQgaXRzIHNxdWFyZSBpcyAxNDY0MXRoZSBudW1iZXIgMTIyIGlzIGV2ZXMgb2RkIGFuZCBpdHMgc3F1YXJl"
    "IGlzIDEyNzY5dGhlIG51bWJlciAxMTQgaXMgZXZlcyAzNDgxdGhlIG51bWJlciA2MCBpcyBldmVuIGFuZCBpdHMgc3F1YQ=="
)
PACKED = (
    "KLUv/SMF8lJsUp0AACg3NDEyMQT8jPdB3z+bxzuCoiM="
)

trained = ZstdDict(base64.b64decode(TRAINED))
raw = ZstdDict(b"the number is even and its square is odd", is_raw=True)
print(trained, len(trained), trained.dict_id, trained.dict_content[-20:])
print(raw, len(raw), raw.dict_id, raw.dict_content)
packed = base64.b64decode(PACKED)
print(zstd.get_frame_info(packed), zstd.decompress(packed, trained))
print(zstd.decompress(packed, zstd_dict=trained.as_digested_dict))
print(zstd.decompress(packed, trained.as_undigested_dict))

data = b"the number 7 is odd and its square is 49, " * 3
for known in (trained, raw):
    for way in (known, known.as_digested_dict, known.as_undigested_dict, known.as_prefix):
        small = zstd.compress(data, zstd_dict=way)
        print(zstd.decompress(small, way) == data, len(small) < len(data) // 2, zstd.get_frame_info(small).dictionary_id)
    for level in (-5, 1, 5, 9, 19):
        many = data * 50 + bytes(range(256)) * 20
        print(zstd.decompress(zstd.compress(many, level, zstd_dict=known), known) == many, end=" ")
    print()
packer = zstd.ZstdCompressor(zstd_dict=trained, options={CompressionParameter.dict_id_flag: 0})
first = packer.compress(data, packer.FLUSH_FRAME)
second = packer.compress(data[:50]) + packer.compress(data[50:]) + packer.flush()
print(zstd.get_frame_info(first).dictionary_id, zstd.decompress(first + second, trained) == data * 2)
named = zstd.compress(data, zstd_dict=trained)


def fails(name: str, content: bytes, known: ZstdDict | tuple[ZstdDict, int] | None) -> None:
    try:
        print(name, zstd.decompress(content, known))
    except (TypeError, zstd.ZstdError) as error:
        print(name, type(error).__name__, error)


fails("without", named, None)
fails("other", named, raw)
fails("prefix", zstd.compress(data, zstd_dict=raw)[:-3], raw.as_prefix)
fails("number", named, (trained, 3))
for content, is_raw in ((b"short", True), (b"without a head", False), (b"\x37\xa4\x30\xec\0\0\0\0rest", False)):
    try:
        print(ZstdDict(content, is_raw=is_raw))
    except ValueError as error:
        print(error)
damaged = ZstdDict(b"\x37\xa4\x30\xec\x05\0\0\0abcdefgh")
print(damaged)
for act in (0, 1):
    try:
        if act:
            zstd.compress(data, zstd_dict=damaged)
        else:
            zstd.ZstdDecompressor(damaged)
    except zstd.ZstdError as error:
        # The reason after the colon depends on the library of the system.
        print(str(error).partition(":")[0])
print(ZstdDict(damaged.dict_content, is_raw=True).as_prefix[1])
content = base64.b64decode(TRAINED)
works = 0
for at in range(8, len(content)):
    changed = ZstdDict(content[:at] + bytes([content[at] ^ 0x55]) + content[at + 1:])
    try:
        works += zstd.decompress(zstd.compress(data, zstd_dict=changed), changed) == data
    except zstd.ZstdError:
        pass
print(works > 200)
