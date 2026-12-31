"""Packed files that are closed after what is below them failed."""
import bz2
import gzip
import io
import lzma
from compression import zstd


def attempt(what: str, file: io.BufferedIOBase, below: io.BytesIO) -> None:
    file.write(b"x" * 100)
    below.close()
    for _ in range(3):
        try:
            file.close()
            print(what, "closed", file.closed)
        except ValueError as error:
            print(what, "ValueError", error, file.closed)


below = [io.BytesIO() for _ in range(4)]
attempt("lzma", lzma.LZMAFile(below[0], "w"), below[0])
attempt("bz2", bz2.BZ2File(below[1], "w"), below[1])
attempt("zstd", zstd.ZstdFile(below[2], "w"), below[2])
attempt("gzip", gzip.GzipFile(fileobj=below[3], mode="w"), below[3])


class Full(io.BytesIO):
    def write(self, data: bytes | bytearray) -> int:
        if self.tell() + len(data) > 30:
            raise PermissionError(13, "No room")
        return super().write(data)


file = lzma.LZMAFile(Full(), "w")
try:
    with file:
        file.write(b"abc" * 100)
except OSError as error:
    print(error, file.closed)
file.close()
