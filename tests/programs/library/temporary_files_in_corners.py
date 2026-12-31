"""Temporary files that are used the wrong way, that have other settings, or no folder."""

import os
import re
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path


def said(what: str, action: Callable[[], object]) -> None:
    try:
        print(what, repr(action()))
    except (ValueError, TypeError, OSError) as error:
        text = str(error).replace("\\\\", "\\").replace(str(HERE), "HERE").replace(os.path.realpath(HERE), "HERE")
        print(what, type(error).__name__, re.sub(r"[a-z0-9_]{8}'$", "NAME'", text))


folder = tempfile.TemporaryDirectory(prefix="corners-", suffix=".d")
HERE = Path(folder.name)
print(repr(folder) == f"<TemporaryDirectory {folder.name!r}>", HERE.name[:8], HERE.suffix)
print(tempfile.gettempprefix(), tempfile.gettempprefixb(), tempfile.template)
print(tempfile.gettempdirb() == os.fsencode(tempfile.gettempdir()), tempfile.gettempdir() == tempfile.tempdir)

# Binary files have no encoding.
said("encoding", lambda: tempfile.NamedTemporaryFile("wb", encoding=sys.argv[0][:0] or "utf-8"))
said("errors", lambda: tempfile.NamedTemporaryFile("w+b", errors="strict"))
said("newline", lambda: tempfile.TemporaryFile("w+b", newline="\n"))
said("both", lambda: tempfile.TemporaryFile("wb", newline="\n", encoding="utf-8"))
said("no folder", lambda: tempfile.mkdtemp(dir=HERE / "not" / "there", prefix="x")[:0])
said("no file", lambda: tempfile.mkstemp(dir=HERE / "not" / "there")[0])

with tempfile.TemporaryFile("wb", dir=HERE) as only:
    print(only.write(b"written"), only.tell(), only.mode, only.readable(), len(os.listdir(HERE)))
with tempfile.TemporaryFile("w+", encoding="utf-8", errors="replace", newline="", dir=HERE) as text:
    text.write("Grüße\r\n€")
    text.seek(0)
    print(repr(text.read()), text.encoding, text.errors, text.mode)

with tempfile.NamedTemporaryFile("w", encoding="utf-8", errors="ignore", dir=HERE, suffix=".txt") as named:
    named.write("Grüße")
    named.flush()
    print(named.encoding, named.errors, os.path.getsize(named.name), os.path.exists(named.name))
print(os.path.exists(named.name), named.closed)

# With `delete_on_close=False` the file is there until the `with` is over.
for mode in ("w", "a"):
    with tempfile.NamedTemporaryFile(mode, dir=HERE, delete_on_close=False) as named:
        named.write("text")
        named.close()
        print(os.path.exists(named.name), Path(named.name).read_text())
    print(os.path.exists(named.name))
with tempfile.NamedTemporaryFile("wb", dir=HERE, delete_on_close=False) as writer:
    writer.write(b"bytes")
    writer.close()
    print(os.path.exists(writer.name), Path(writer.name).read_bytes())
print(os.path.exists(writer.name))
with tempfile.NamedTemporaryFile(dir=HERE, delete_on_close=False) as both:
    both.write(b"bytes")
    both.seek(1)
    print(both.read(2), both.tell())
    both.close()
    print(os.path.exists(both.name))
print(os.path.exists(both.name))
kept = tempfile.NamedTemporaryFile("w", dir=HERE, delete=False)
kept.write("kept")
kept.close()
print(Path(kept.name).read_text())
os.unlink(kept.name)

# What is in memory first.
for size in (0, 4, 100):
    with tempfile.SpooledTemporaryFile(size, "w+", encoding="utf-8", newline="\n", dir=HERE) as spooled:
        spooled.writelines(["one\n", "two\n", "Grüße\n"])
        print(size, spooled.tell(), spooled.seek(0), repr(spooled.readline()), spooled.encoding, spooled.mode)
        print(spooled.seek(0, 1), spooled.seek(0, 2), spooled.truncate(4), spooled.seek(0), repr(spooled.read()))
        spooled.rollover()
        spooled.rollover()
        print(spooled.tell(), spooled.closed)
        said("behind", lambda: spooled.seek(1, 2))
        said("around", lambda: spooled.seek(1, 1))
        said("whence", lambda: spooled.seek(1, 5))
        said("negative", lambda: spooled.seek(-1))
    print(spooled.closed)
    said("closed", spooled.__enter__)
    said("closed", lambda: spooled.write("x"))
for size in (0, 4, 100):
    with tempfile.SpooledTemporaryFile(size, dir=HERE) as raw:
        raw.writelines([b"one\n", b"two\n", b"three\n"])
        print(raw.tell(), raw.seek(-6, 2), raw.read1(3), raw.read(2), raw.mode, raw.seek(0), raw.readline(), raw.readlines())
        print(raw.truncate(8), raw.truncate(3), raw.seek(0), raw.read1(), raw.read(None), raw.seek(9), raw.write(b"x"))
        raw.flush()
        print(raw.seek(0), raw.read(), raw.closed)
    said("closed", raw.__enter__)

folder.cleanup()
print(HERE.exists())
said("gone", lambda: tempfile.mkdtemp(dir=HERE)[:0])
said("gone", lambda: tempfile.NamedTemporaryFile(dir=HERE))
