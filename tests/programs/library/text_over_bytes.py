"""`TextIOWrapper` over other files, and the base classes of all files."""

from collections.abc import Callable
import io, sys


def t(f: Callable[[], object]) -> None:
    try:
        r = f()
        print("ok", r)
    except Exception as e:
        print(type(e).__name__, e)


b = io.BytesIO()
w = io.TextIOWrapper(b, encoding="utf-8")
print(w.write("héy\n"), b.getvalue(), w.tell(), b.getvalue(), w.closed)
print(w.line_buffering, w.write_through, w.encoding, w.errors)
w.write("x" * 8190)
print(len(b.getvalue()))
w.write("yyyyyy")
print(len(b.getvalue()))
w.flush()
print(len(b.getvalue()))
print(w)
t(lambda: w.name)
c = w.detach()
print(c is b, b.closed)
t(lambda: w.write("a"))
t(lambda: w.detach())


def gone(b: io.BytesIO) -> None:
    w = io.TextIOWrapper(b, encoding="utf-8")
    w.write("abc")


gone(b)
print(b.closed)
b = io.BytesIO(b"a\r\nb\rc\nd")
r = io.TextIOWrapper(b, encoding="utf-8")
print([l for l in r])
r.seek(0)
print(repr(r.read(3)))
print(repr(r.readline()), repr(r.read()))
r = io.TextIOWrapper(io.BytesIO(b"a\r\nb\rc\nd"), encoding="ascii", newline="")
print([l for l in r])
r = io.TextIOWrapper(io.BytesIO("äö\nü\n".encode()), encoding="utf-8")
print(r.readline(), r.tell(), r.read(1), r.tell(), r.seek(0, 2), r.tell(), r.seek(4), repr(r.read()))
r = io.TextIOWrapper(io.BytesIO("äö\nü\n".encode("latin-1")), encoding="latin-1")
print(r.read())
r = io.TextIOWrapper(io.BytesIO(b"\xff"), encoding="utf-8", errors="replace")
print(r.read(), r.errors)
w = io.TextIOWrapper(io.BytesIO(), encoding="ascii", newline="\r\n", line_buffering=True)
w.write("a\nb")
print(w.line_buffering)
t(lambda: w.write("é"))
t(lambda: w.read())
w.close()
print(w.closed)
t(lambda: w.write("a"))
sys.stdout.reconfigure(encoding="utf-8", errors="replace", line_buffering=True)
print(sys.stdout.line_buffering, sys.stdout.errors, sys.stdout.encoding)
d = io.IncrementalNewlineDecoder(None, True)
print(repr(d.decode("a\r")), repr(d.decode("\nb\rc")), d.newlines, repr(d.decode("\r", True)), d.getstate())
d.reset()
print(d.newlines, repr(d.decode("x\n")), d.newlines)
x = io.BytesIO(b"abcdef")
ba = bytearray(4)
print(x.readinto(ba), ba, x.read1(1), x.getbuffer().tolist())
with x.getbuffer() as view:
    view[0] = 65
print(x.getvalue(), io.text_encoding(None), io.text_encoding("a"), io.DEFAULT_BUFFER_SIZE)


def show(r: io.Reader[str], w: io.Writer[str]) -> None:
    w.write(r.read())


s = io.StringIO()
show(io.StringIO("text"), s)
print(s.getvalue())


def is_open(f: io.IOBase) -> bool:
    return not f.closed


print(is_open(s), isinstance(s, io.IOBase), isinstance(s, io.TextIOBase), isinstance(3, io.IOBase))
print(isinstance(x, io.TextIOBase), isinstance(x, io.BufferedIOBase))


class Tee(io.TextIOBase):
    def __init__(self) -> None:
        self.parts: list[str] = []

    def write(self, text: str) -> int:
        self.parts.append(text)
        return len(text)


with Tee() as tee:
    print("hi", file=tee)
    print(tee.parts, tee.closed)
print(tee.closed)
t(lambda: tee.flush())
try:
    raise io.BlockingIOError("x")
except BlockingIOError as e:
    print(e, io.BlockingIOError is BlockingIOError) if False else print(e)
