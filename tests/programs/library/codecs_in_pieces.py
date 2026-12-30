"""Text in many encodings with the module `codecs`, as a whole, in pieces and in files."""

import codecs
import io
import os
import sys
import tempfile

n = len(sys.argv)
print(codecs.encode("Hello, World 1é", "rot13"), codecs.decode("Uryyb", "rot_13"), codecs.encode(b"ab\xff", "hex"))
print(codecs.decode(b"616263", "hex"), codecs.encode(b"some bytes " * 9, "base64"), codecs.decode(b"YWI=\n", "base64"))
print(codecs.encode(b"a b=\xff\n", "quopri"), codecs.decode(b"a=20b=3D", "quopri"))
print(codecs.encode("aé" * n), codecs.encode("é€", "utf-16"), codecs.decode(b"\xc3\xa9"), codecs.decode(b"\x80", "cp1252"))
print(codecs.encode("é", "ascii", "replace"), codecs.decode(b"\xffa", errors="ignore"))
for name in ["utf8", "Latin 1", "windows-1252", "U16", "mac_roman", "ISO_8859-15", "nothing"]:
    try:
        print(codecs.lookup(name).name, end=" ")
    except LookupError as error:
        print(error)
print(codecs.getencoder("utf-8")("é"), codecs.getdecoder("ascii")(b"ab"), codecs.lookup("utf8").encode("a€"))
print(codecs.BOM_UTF8, codecs.BOM_UTF16_LE, codecs.BOM_UTF32_BE, codecs.BOM)
decoder = codecs.getincrementaldecoder("utf-8")()
print([decoder.decode(piece) for piece in (b"a\xc3", b"\xa9\xe2\x82", b"\xac", b"", b"\xf0\x9f\x98", b"\x80b")])
try:
    print(decoder.decode(b"\xe2", True))
except UnicodeDecodeError as error:
    print(error)
decoder.reset()
wide = codecs.getincrementaldecoder("utf-16")(errors="replace")
print([wide.decode(piece) for piece in (b"\xff", b"\xfea", b"\0=\xd8", b"\0\xde", b"x")], wide.decode(b"", True))
encoder = codecs.getincrementalencoder("utf-16")()
print(encoder.encode("a"), encoder.encode("b"), encoder.reset(), encoder.encode("c", True))
print(list(codecs.iterdecode([b"\xc3", b"\xa9a"], "utf-8")), list(codecs.iterencode(["é", "", "a"], "utf-8-sig")))
data = "aé\nb\x85c\r\nd\u2028e".encode()
print([*codecs.getreader("utf-8")(io.BytesIO(data))])
reader = codecs.getreader("utf-8")(io.BytesIO(data))
print(repr(reader.read(2)), repr(reader.readline()), repr(reader.readline(keepends=False)), reader.readlines(), repr(reader.read()))
target = io.BytesIO()
writer = codecs.getwriter("utf-16")(target)
writer.write("a")
writer.writelines(["b", "c"])
print(target.getvalue())
strict = codecs.getwriter("ascii")(target)
try:
    strict.write("é")
except UnicodeEncodeError as error:
    print(error)
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "text.txt")
    with codecs.open(path, "w", encoding="utf-8") as file:
        file.write("aé\r\nb\n")
        file.writelines(["c\n", "d"])
    print(file.closed, file.encoding)
    with codecs.open(path, "r", "utf-8") as file:
        print(repr(file.read()), [*file], file.seek(0), repr(file.readline()), file.readlines())
    with codecs.open(path, "a", "latin-1") as file:
        file.write("é")
    with codecs.open(path, encoding="utf-8", errors="ignore") as file:
        for line in file:
            print(repr(line), end=" ")
    print()
    try:
        with codecs.open(path, encoding="utf-8") as file:
            file.read()
    except UnicodeDecodeError as error:
        print(error)
for text in [b"zz", b"616"]:
    try:
        codecs.decode(text, "hex")
    except ValueError as error:
        print(type(error).__name__, error)
