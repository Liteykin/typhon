"""The modules that offer what other ones have, under names of their own."""

import posix
import sys
from compression import gzip, zlib
import compression.bz2
from compression.lzma import decompress

data = b"abc" * 100 * len(sys.argv)
print(gzip.decompress(gzip.compress(data)) == data, len(zlib.compress(data)), compression.bz2.decompress(compression.bz2.compress(data)) == data)
print(posix.getpid() > 0, posix.getcwd() == posix.getcwd(), posix.O_RDONLY, posix.stat(".").st_mode > 0, posix.strerror(2))
posix.write(1, b"done\n")
posix._exit(0)
