"""Data that can't be packed, dictionaries that are smaller than the data, and long repeats."""
import lzma
import random

random.seed(7)
NOISE = random.randbytes(150_000)
TEXT = b"".join([b"%d apples and %d pears\n" % (random.randrange(99), random.randrange(9)) for _ in range(6000)])
for data in (NOISE, NOISE[:70_000] + TEXT + NOISE[:70_000], TEXT * 3, bytes(1_000_000), b"ab" * 200_000):
    for options in ({"preset": 0}, {"preset": 6}, {"dict_size": 4096}, {"dict_size": 65536, "preset": 1}):
        chain = [{"id": lzma.FILTER_LZMA2} | options]
        packed = lzma.compress(data, filters=chain)
        print(len(data), options, lzma.decompress(packed) == data)
        reader, out, at = lzma.LZMADecompressor(), bytearray(), 0
        while not reader.eof:
            step = b""
            if reader.needs_input:
                step = packed[at:at + 7001]
                at += 7001
            out += reader.decompress(step, 30_011)
        print(out == data, reader.unused_data)
    older = lzma.compress(data, lzma.FORMAT_ALONE, filters=[{"id": lzma.FILTER_LZMA1, "dict_size": 1 << 16}])
    print(lzma.decompress(older) == data)
