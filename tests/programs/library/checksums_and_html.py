"""`zlib.crc32`, `zlib.adler32` and `html.escape`."""

import html
import sys
import zlib
from html import escape
from zlib import adler32

one = len(sys.argv)
data = f"checksum {one}".encode()
print(zlib.crc32(data), zlib.adler32(data), zlib.crc32(b""), adler32(b""))
print(hex(zlib.crc32(bytearray(data), one)), hex(adler32(bytearray(data), one)))

# In parts, it is the same as at once.
long = bytes(range(256)) * (100 * one)
crc, adler = 0, 1
for start in range(0, len(long), 1000):
    crc = zlib.crc32(long[start:start + 1000], crc)
    adler = zlib.adler32(long[start:start + 1000], adler)
print(crc == zlib.crc32(long), adler == zlib.adler32(long), crc, adler)
print(adler32(b"\xff" * 10_000 * one), adler32(b"abc", 65530), adler32(b"abc", 0xFFFF_FFFF))

text = "<a href=\"x?a=1&b=2\">it's & \u00e9 &amp;</a>"
print(escape(text))
print(html.escape(text, quote=False), html.escape(text[:one], False), escape(s="'"))
