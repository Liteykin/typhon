"""Bytes that mean nothing in an encoding, and letters that it lacks, with every way to go on after them."""

WAYS = ("strict", "ignore", "replace", "backslashreplace", "xmlcharrefreplace")


def read(data: bytes, encoding: str, errors: str) -> str:
    try:
        return ascii(data.decode(encoding, errors))
    except UnicodeDecodeError as error:
        return f"{error.encoding} {error.start}:{error.end} {error.reason}"


def written(text: str, encoding: str, errors: str) -> str:
    try:
        return repr(text.encode(encoding, errors))
    except UnicodeEncodeError as error:
        return str(error)


units = (
    b"", b"a", b"\xff\xfe", b"\xfe\xff", b"\xff\xfea\x00", b"\xfe\xff\x00a", b"a\x00b", b"\x00\xd8", b"\x00\xd8a\x00",
    b"\x00\xdca\x00", b"\xd8\x00\xdc\x00", b"\x00\xd8\x00\xdc", b"\xd8\x00\x00a", b"\xdc\x00\x00a",
    b"\xff\xfe\x00\x00a\x00\x00\x00", b"\x00\x00\xfe\xff\x00\x00\x00a", b"\x00\xd8\x00\x00", b"\x00\x00\xd8\x00",
    b"\x00\x00\x11\x00", b"\x00\x11\x00\x00", b"a\x00\x00", b"abcdef",
)
for encoding in ("utf-16", "utf-16-le", "utf-16-be", "utf-32", "utf-32-le", "utf-32-be"):
    for data in units:
        print(encoding, data, *[read(data, encoding, errors) for errors in WAYS[:4]])
escapes = (
    b"\\", b"a\\", b"\\x4", b"\\x41", b"\\u004", b"\\u0041\\U00000041\\U0001f600\\U00110000", b"\\u", b"\\\nx",
    b"\\q\\a\\b\\f\\n\\r\\t\\v\\0\\101\\400\\777\\8", b"\\'\\\"\\\\", b"\\\\u0041", b"\\\\\\u0041", b"\xe9\x80",
)
for encoding in ("unicode_escape", "raw_unicode_escape"):
    for data in escapes:
        print(encoding, data, *[read(data, encoding, errors) for errors in WAYS[:4]])
tables = ("cp1252", "cp1251", "koi8-r", "iso8859-15", "cp437", "mac-roman")
for encoding in (*tables, "utf-8", "utf-8-sig", "ascii", "latin-1"):
    print(encoding, *[read(bytes(range(128, 256)), encoding, errors) for errors in WAYS[:4]])
for encoding in ("utf-16", "utf-32-be", "unicode_escape", "raw_unicode_escape", *tables, "utf-8-sig", "ascii", "latin-1"):
    for text in ("", "é€😀", "\t\n\r\\\x00\x7f\x80\xff'\"", "Ж", "\ufeffa"):
        print(encoding, ascii(text), *[written(text, encoding, errors) for errors in WAYS])
