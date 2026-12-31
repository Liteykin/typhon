"""The options of `compression.zstd`, their bounds, and the errors for others."""
import compression.zstd as zstd
from compression.zstd import CompressionParameter, DecompressionParameter, Strategy, ZstdCompressor, ZstdDecompressor

print(zstd.COMPRESSION_LEVEL_DEFAULT, [strategy.name for strategy in Strategy], int(Strategy.btultra2))
for parameter in CompressionParameter:
    print(parameter.name, parameter.value, end=" ")
    # Older versions of the library of the system know one way less to match over a long distance.
    is_same = parameter.value < 400 and parameter != CompressionParameter.enable_long_distance_matching
    print(*(parameter.bounds() if is_same else ()))
print([(parameter.name, parameter.bounds()) for parameter in DecompressionParameter])

data = b"".join(b"%d and %d, " % (number, number * number % 97) for number in range(3000))
C = CompressionParameter
for options in (
    {C.compression_level: 7}, {C.window_log: 12}, {C.hash_log: 8, C.chain_log: 7}, {C.search_log: 5, C.strategy: 5},
    {C.min_match: 3}, {C.min_match: 7, C.target_length: 30}, {C.strategy: int(Strategy.fast)},
    {C.strategy: 2, C.compression_level: 12}, {C.strategy: 3}, {C.strategy: 4}, {C.strategy: 9}, {C.nb_workers: 0},
    {C.checksum_flag: 1}, {C.content_size_flag: 0}, {C.compression_level: -3, C.window_log: 10}, {C.window_log: 0},
):
    small = zstd.compress(data, options=options)
    print(zstd.decompress(small) == data, len(small) < len(data) // 2, zstd.get_frame_info(small), small[4] & 0x24)
print(zstd.decompress(zstd.compress(data, options={100: 5, 201: 1})) == data, zstd.decompress(zstd.compress(b"", 5)))


def fails(options: dict[CompressionParameter, int]) -> None:
    try:
        ZstdCompressor(options=options)
        print("works")
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)


fails({C.compression_level: 23})
fails({C.compression_level: -131073})
fails({C.window_log: 9})
fails({C.window_log: 32})
fails({C.chain_log: 31, C.window_log: 4})
fails({C.strategy: 10})
fails({C.min_match: 2})
fails({C.target_length: -1})
fails({C.ldm_min_match: 3})
fails({C.checksum_flag: 5, C.dict_id_flag: -1})
for numbers in ({999: 1}, {5: 5, 6: 7}, {101: 15}):
    try:
        ZstdCompressor(options=numbers)
        print("works")
    except ValueError as error:
        print(error)
    try:
        ZstdDecompressor(options=numbers)
        print("works")
    except ValueError as error:
        print(error)
for level in (23, -131073, 1 << 40):
    try:
        zstd.compress(b"", level)
    except ValueError as error:
        print(error)
try:
    ZstdCompressor(3, {C.window_log: 12})
except TypeError as error:
    print(error)
try:
    ZstdCompressor(options={DecompressionParameter.window_log_max: 12})
except TypeError as error:
    print(error)
try:
    ZstdDecompressor(options={C.window_log: 12})
except TypeError as error:
    print(error)
large = ZstdCompressor(options={C.window_log: 20})
frame = large.compress(data) + large.flush()
for most in (0, 10, 19, 20, 31, 9, 32):
    try:
        print(most, zstd.decompress(frame, options={DecompressionParameter.window_log_max: most}) == data)
    except (ValueError, zstd.ZstdError) as error:
        print(most, error)

packer = ZstdCompressor()
for mode in (-1, 3):
    try:
        packer.compress(b"", mode)
    except ValueError as error:
        print(error)
try:
    packer.flush(packer.CONTINUE)
except ValueError as error:
    print(error)
packer.compress(b"abc")
for size in (-1, 1 << 64, 5):
    try:
        packer.set_pledged_input_size(size)
    except ValueError as error:
        print(error)

for frame in (b"", b"\x28", b"\x28\xb5\x2f\xfd", b"\x28\xb5\x2f\xfd\x20", b"abcdefgh", b"\x28\xb5\x2f\xfd\x08\x03"):
    try:
        print(zstd.get_frame_info(frame))
    except zstd.ZstdError as error:
        print(error)
    try:
        print(zstd.decompress(frame))
    except zstd.ZstdError as error:
        print(error)
for frame in (b"", b"\x28\xb5\x2f\xfd\x20\x03\x19\0\0ab", b"\x50\x2a\x4d\x18\x05\0\0\0ab"):
    try:
        print(zstd.get_frame_size(frame))
    except zstd.ZstdError as error:
        print(error)
