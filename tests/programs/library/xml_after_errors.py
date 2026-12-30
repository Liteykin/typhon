"""An XML parser that gets more text after an error."""

from xml.parsers import expat

DOCUMENTS = [
    ["<a>\n<b></a>", "", ""],
    ["<a><b></a>", "", ""],
    ["<a>\n", "<b>\n x", "\nabc</a>", "more\n\n", "x", ""],
    ["<a>xx</a>", "<b/>\nfoo", "y", ""],
    ["<a>xx</a>", "", "y", ""],
    ["", "y", ""],
    ["<a b='1' b='2'>", ""],
    ["<a>&x;\n&y;", ""],
    ["<a>&#0;\n&y;", "\n", ""],
    ["<a", "\n x", "=5>", ""],
    ["<a>\n\n<b", "\n x", "=5>", "\r\n", ""],
    ["<a", "", "x", ""],
    ["<a>\n", "</b", "c>", "<a>zz", "\n", ""],
    ["<?xml version='1.0' encoding='utf-8'?>\n<a>\n</b>", "x", ""],
]


def read(pieces: list[bytes] | list[str]) -> None:
    parser = expat.ParserCreate()
    is_wrong = False
    for index, piece in enumerate(pieces):
        try:
            parser.Parse(piece, index == len(pieces) - 1)
            print(" ", parser.CurrentLineNumber, parser.CurrentColumnNumber, parser.CurrentByteIndex)
        except expat.ExpatError as error:
            print(" ", error.code, parser.CurrentByteIndex, parser.ErrorCode)
            # Older versions of `expat`, such as the one of macOS, count wrong after the first one.
            if not is_wrong:
                print("   ", error.lineno, error.offset)
            is_wrong = True


for document in DOCUMENTS:
    print(document)
    read(document)
    read([piece.encode() for piece in document])
read([b"<a>\xff", b"z", b""])
