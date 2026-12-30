"""The five parts of the errors for text and bytes that don't fit, whoever raises them."""

import os
import sys
import tempfile

n = len(sys.argv)


def tell(error: UnicodeError) -> None:
    print(error)
    print(repr(error))
    if isinstance(error, UnicodeDecodeError):
        print(error.encoding, error.object, error.start, error.end, error.reason)
        print(error.object[error.start:error.end], len(error.object))
    elif isinstance(error, UnicodeEncodeError):
        print(error.encoding, repr(error.object), error.start, error.end, error.reason)


for data in [b"ab\xff'\n\"" + bytes([n]), b"\xe2\x82", b"\\x00\x00\xc3("]:
    for encoding in ["utf-8", "ascii"]:
        try:
            print(repr(data.decode(encoding)))
        except UnicodeError as error:
            tell(error)

for text in ["a\n'\"\u00e9\u20ac\U0001f600", "\u00e9" * n]:
    for encoding in ["latin-1", "ascii"]:
        try:
            print(text.encode(encoding))
        except UnicodeError as error:
            tell(error)

tell(UnicodeDecodeError("x'y", b"abc\x00\\", 1, 2, "bad"))
other = UnicodeTranslateError("a\tb", 1, 2, "bad")
print(other, repr(other), repr(other.object))

path = os.path.join(tempfile.mkdtemp(), "text")
for content in [b"one\ntwo'\xff\xfe\n", b"one\r\ntwo\xe2\x82", b"one\n" * 5000 + b"\xc3(", b"\xff\n" * 2]:
    with open(path, "wb") as file:
        file.write(content)
    try:
        with open(path, encoding="utf-8") as file:
            print(len(file.read()))
    except UnicodeDecodeError as error:
        print(str(error), error.object[-5:], len(error.object))
    try:
        with open(path, encoding="utf-8") as file:
            for line in file:
                n += 1
    except ValueError as error:
        print(n, error, len(repr(error)))
