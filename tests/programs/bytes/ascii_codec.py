"""ASCII checks exactly the input bytes even if they make a valid UTF-8 sequence."""

for encoding in ("ascii", "ASCII", "us-ascii", "646"):
    for raw in (b"", b"\0a\x7f", b"\xc3\xa9", b"x\x80\xffy", bytes(range(256))):
        for errors in ("ignore", "replace", "backslashreplace"):
            print(repr(raw.decode(encoding, errors)), repr(bytearray(raw).decode(encoding, errors)))
        try:
            print(repr(raw.decode(encoding)))
        except UnicodeDecodeError as err:
            print(err.encoding, err.start, err.end, err.reason)
    for text in ("", "abc", "Aé😺ß", "éé"):
        try:
            print(text.encode(encoding))
        except UnicodeEncodeError as error:
            print(error.encoding, error.start, error.end, error.reason)
