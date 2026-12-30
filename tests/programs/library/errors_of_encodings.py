"""`object`, `start` and `end` of the errors of encodings, however they were made."""

import sys


def show(error: UnicodeError) -> None:
    if isinstance(error, UnicodeDecodeError):
        print(error.encoding, error.object, error.object[error.start:error.end], error.reason)
    elif isinstance(error, UnicodeEncodeError):
        print(error.encoding, repr(error.object), repr(error.object[error.start:error.end]), error.reason)


for data in (b"a\xff'\n\"", b"\\\\x41 \t\r\0\x7f\x80, b'", b"\xc3"):
    try:
        print(data.decode())
    except UnicodeDecodeError as error:
        show(error)
for text in ("é'\"\\\n\t", "\x01\x7fa\u20ac\U0001f600\\x41, 'é", "\x80"):
    try:
        print(text.encode(sys.argv[1] if len(sys.argv) > 1 else "ascii"))
    except UnicodeEncodeError as error:
        show(error)
try:
    raise UnicodeTranslateError("a\u20acb", 1, 2, "no word for it")
except UnicodeTranslateError as error:
    print(error.object, error)


def given(data: bytes, name: str) -> object:
    try:
        return data.decode(name)
    except UnicodeDecodeError as error:
        return error.args, error.args is error.args, str(error)


print(given(b"ab\xff", "utf-8"), given(b"ab\xe2\x82", "ascii"), given(b"a\xe2\x82", "utf-8"))
