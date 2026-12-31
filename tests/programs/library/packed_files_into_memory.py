"""Files of `gzip` and `zipfile` that are read into memory which is there already, or part by part."""
import gzip
import io
import zipfile

text = b"".join([b"line %d of the text\n" % number for number in range(5000)])
packed = gzip.compress(text, mtime=0) + gzip.compress(b"another part", mtime=0)
file = io.BytesIO()
with zipfile.ZipFile(file, "w", zipfile.ZIP_DEFLATED) as archive:
    archive.writestr("text", text)
    archive.writestr("none", b"")


def read[F: (gzip.GzipFile, zipfile.ZipExtFile)](made: F) -> None:
    print(made.peek(1)[:4], made.tell(), made.read1(5), made.tell(), made.read1(0))
    some = bytearray(9)
    print(made.readinto(some), some, made.tell())
    print(made.readinto(memoryview(some)[2:4]), some, made.readinto1(memoryview(some)[8:]), some, made.tell())
    print(made.readinto1(some) > 0, len(made.read1(100)) > 0, made.readinto(bytearray()))
    large = bytearray(200000)
    before = made.tell()
    count = made.readinto(large)
    print(large[:count][-12:], count == made.tell() - before, made.readinto(some), made.peek(1), made.read1(-1), some)
    try:
        made.detach()
    except io.UnsupportedOperation as error:
        print(error)


with gzip.open(io.BytesIO(packed)) as made:
    read(made)
with zipfile.ZipFile(file) as archive:
    with archive.open("text") as entry:
        read(entry)
    with archive.open("none") as entry:
        print(entry.readinto(bytearray(4)), entry.peek(1), entry.read1(-1))
with gzip.GzipFile(fileobj=io.BytesIO(), mode="wb") as made:
    for number in range(4):
        try:
            if number == 0:
                made.peek(1)
            elif number == 1:
                made.read1()
            elif number == 2:
                made.readinto(bytearray(1))
            else:
                made.readinto1(memoryview(bytearray(1)))
        except OSError as error:
            print(error)
try:
    made.peek(1)
except ValueError as error:
    print(error)
