"""Random texts and bytes in all encodings."""

import random
import sys

random.seed(int(sys.argv[1]))
NAMES = """utf-8 ascii latin-1 utf-8-sig utf-16 utf-16-le utf-16-be utf-32 utf_32_le utf-32-be unicode_escape raw_unicode_escape
iso8859-2 iso8859-3 iso8859-4 iso8859-5 iso8859-6 iso8859-7 iso8859-8 iso8859-9 iso8859-10 iso8859-11 iso8859-13 iso8859-14
iso8859-15 iso8859-16 cp1250 cp1251 cp1252 cp1253 cp1254 cp1255 cp1256 cp1257 cp1258 cp437 cp850 cp852 cp855 cp858 cp862
cp866 cp874 koi8-r koi8-u mac-roman""".split()
ERRORS = ["strict", "strict", "ignore", "replace", "backslashreplace", "xmlcharrefreplace", "odd"]
LETTERS = "ab\\\\\n\t'\"\x00\x7f\x81é¤ÿ€жДЖ你😀\ufeff\u05d0\u0e01│"
PIECES = [b"\\", b"x", b"u", b"U", b"0", b"4", b"1", b"7", b"f", b"n", b"\n", b"\\u00e9", b"\\U0001f600", b"\\x41", b"a", b"z"]


def bytes_of(name: str) -> bytes:
    if "escape" in name:
        return b"".join(random.choices(PIECES, k=random.randrange(9)))
    if "16" in name or "32" in name:
        some = [b"\xff\xfe", b"\xfe\xff", b"\0\0", b"\0\xd8", b"\0\xdc", b"a\0", b"\0a", b"\x01", b"\x10\0", b"\0\0\0\0"]
        return b"".join(random.choices(some, k=random.randrange(7)))
    return bytes(random.choices(range(256), k=random.randrange(6)))


for _ in range(4000):
    name, errors = random.choice(NAMES), random.choice(ERRORS)
    text = "".join(random.choices(LETTERS, k=random.randrange(6)))
    data = bytes_of(name)
    print(name, errors, ascii(text), data)
    try:
        print(text.encode(name, errors))
    except UnicodeEncodeError as error:
        print(error, error.encoding, error.start, error.end, error.reason)
    except LookupError as error:
        print(error)
    try:
        print(ascii(data.decode(name, errors)))
    except UnicodeDecodeError as error:
        print(error, error.encoding, error.start, error.end, error.reason)
    except (LookupError, TypeError) as error:
        print(error)
