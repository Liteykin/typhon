"""`TemporaryDirectory`, `mkdtemp` and `gettempdir`."""

import os
import tempfile
from pathlib import Path

with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / "a.txt"
    path.write_text("one\ntwo\n")
    print(path.read_text().splitlines(), os.listdir(folder))
print(os.path.exists(folder))
other = tempfile.mkdtemp(prefix="typed-")
print(os.path.basename(other).startswith("typed-"), os.path.isdir(other), os.listdir(other))
os.rmdir(other)
print(os.path.isdir(tempfile.gettempdir()))
