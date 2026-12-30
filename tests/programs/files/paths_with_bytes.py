"""What a path reads and writes as bytes, and one name for several kinds of files."""

import io
from pathlib import Path
import tempfile

with tempfile.TemporaryDirectory() as d:
    p = Path(d) / "x.bin"
    print(p.write_bytes(b"ab\ncd\n"), p.read_bytes(), p.stat().st_size)
    with p.open("rb") as f:
        print(f.readline(), type(f).__name__)
    with p.open("ab") as f:
        print(f.write(b"!"), f.mode)
    with p.open("r+b") as f:
        print(f.read(1), f.write(b"X"), f.mode)
    print(p.read_bytes(), p.read_text())
    with p.open() as f:
        print(f.readline())
    with p.open("w") as f:
        print(f.write("text"), f.encoding)


def several() -> None:
    f = io.BytesIO(b"xy")
    print(f.read(), f.getvalue())
    f = io.StringIO("text")
    print(f.read(1), f.getvalue())


several()
