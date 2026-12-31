"""The modules that offer what other ones have, under names of their own."""

import sys
from compression import gzip, zlib
import compression.bz2
from compression.lzma import decompress

data = b"abc" * 100 * len(sys.argv)
print(gzip.decompress(gzip.compress(data)) == data, zlib.decompress(zlib.compress(data)) == data, compression.bz2.decompress(compression.bz2.compress(data)) == data)
