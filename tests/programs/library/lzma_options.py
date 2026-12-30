"""What `lzma` refuses, and chains of filters."""
import lzma
from collections.abc import Callable

DATA = bytes([(at * 7 + at // 100) & 255 for at in range(3000)]) * 2


def show(name: str, make: Callable[[], object]) -> None:
    try:
        found = make()
        print(name, type(found).__name__)
    except (lzma.LZMAError, ValueError, OverflowError, TypeError, EOFError) as error:
        print(name, type(error).__name__, error)


show("check 99", lambda: lzma.compress(DATA, check=99))
show("check 2", lambda: lzma.compress(DATA, check=2))
show("check alone", lambda: lzma.compress(DATA, format=lzma.FORMAT_ALONE, check=lzma.CHECK_CRC32))
show("format 9", lambda: lzma.compress(DATA, format=9))
show("raw", lambda: lzma.compress(DATA, format=lzma.FORMAT_RAW))
show("preset 10", lambda: lzma.compress(DATA, preset=10))
show("preset -1", lambda: lzma.compress(DATA, preset=-1))
show("both", lambda: lzma.compress(DATA, preset=1, filters=[{"id": lzma.FILTER_LZMA2}]))
show("none", lambda: lzma.compress(DATA, filters=[]))
show("no id", lambda: lzma.compress(DATA, filters=[{"dist": 3}]))
show("id 99", lambda: lzma.compress(DATA, filters=[{"id": 99}]))
show("many", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_DELTA}] * 5))
show("bad", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_LZMA2, "dist": 3}]))
show("bad delta", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_DELTA, "preset": 3}]))
show("preset 77", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_LZMA2, "preset": 77}]))
show("alone chain", lambda: lzma.compress(DATA, format=lzma.FORMAT_ALONE, filters=[{"id": lzma.FILTER_LZMA2}]))
show("delta last", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_DELTA}]))
for dist in (1, 2, 100, 256):
    chain = [{"id": lzma.FILTER_DELTA, "dist": dist}, {"id": lzma.FILTER_LZMA2, "preset": 5}]
    packed = lzma.compress(DATA, filters=chain)
    print(dist, packed[12:20].hex(), lzma.decompress(packed) == DATA)
    raw = lzma.compress(DATA, format=lzma.FORMAT_RAW, filters=chain)
    print(len(raw) < len(packed), lzma.decompress(raw, lzma.FORMAT_RAW, filters=chain) == DATA)
for more in (
    {"dict_size": 4096}, {"lc": 0, "lp": 2, "pb": 0}, {"mode": lzma.MODE_FAST, "mf": lzma.MF_HC3, "nice_len": 8},
    {"mode": lzma.MODE_NORMAL, "mf": lzma.MF_BT2, "nice_len": 273, "depth": 3},
    {"mf": lzma.MF_BT3}, {"mf": lzma.MF_HC4},
):
    options = {"id": lzma.FILTER_LZMA2} | more
    packed = lzma.compress(DATA, filters=[options])
    print(more, len(packed) < len(DATA) // 10, lzma.decompress(packed) == DATA)
show("lc 5", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_LZMA2, "lc": 3, "lp": 2}]))
show("small dict", lambda: lzma.compress(DATA, filters=[{"id": lzma.FILTER_LZMA2, "dict_size": 100}]))

packer = lzma.LZMACompressor()
parts = [packer.compress(DATA[:100]), packer.compress(b""), packer.compress(DATA[100:]), packer.flush()]
print(lzma.decompress(b"".join(parts)) == DATA)
show("flush", packer.flush)
show("compress", lambda: packer.compress(b"a"))

show("raw limit", lambda: lzma.LZMADecompressor(lzma.FORMAT_RAW, 1000, [{"id": lzma.FILTER_LZMA2}]))
show("limit", lambda: lzma.decompress(lzma.compress(DATA), memlimit=1000))
show("filters", lambda: lzma.LZMADecompressor(filters=[{"id": lzma.FILTER_LZMA2}]))
show("format", lambda: lzma.LZMADecompressor(77))
show("no filters", lambda: lzma.LZMADecompressor(lzma.FORMAT_RAW))
show("nothing", lambda: lzma.decompress(b""))
show("cut", lambda: lzma.decompress(lzma.compress(DATA)[:-5]))
show("text", lambda: lzma.decompress(b"no such thing, but long enough to be one"))
show("xz as alone", lambda: lzma.decompress(lzma.compress(DATA), lzma.FORMAT_ALONE))
show("two", lambda: lzma.decompress(lzma.compress(b"ab") + bytes(8) + lzma.compress(b"cd")))
show("garbage", lambda: lzma.decompress(lzma.compress(b"ab") + b"garbage"))

reader = lzma.LZMADecompressor()
packed = lzma.compress(DATA) + b"rest"
found = reader.decompress(packed, 10)
while not reader.eof:
    found += reader.decompress(b"", 700)
print(found == DATA, reader.unused_data, reader.needs_input)
show("after the end", lambda: reader.decompress(b"a"))
slow = lzma.LZMADecompressor()
print(b"".join([slow.decompress(packed[at:at + 1]) for at in range(len(packed) - 4)]) == DATA, slow.eof)
print([lzma.is_check_supported(check) for check in range(17)])
