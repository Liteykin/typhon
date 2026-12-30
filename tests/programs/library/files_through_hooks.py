"""`fileinput` with functions that open the files."""

import bz2
import fileinput
import gzip
import os
import tempfile
from io import TextIOBase, StringIO


def shouted(name: str, mode: str) -> TextIOBase:
    return StringIO(f"{os.path.basename(name).upper()} {mode}\n")


with tempfile.TemporaryDirectory() as folder:
    plain, packed, other = [os.path.join(folder, name) for name in ("a.txt", "b.gz", "c.bz2")]
    with open(plain, "wb") as file:
        file.write(b"one\xff\ntwo\n")
    with gzip.open(packed, "wt") as text:
        text.write("b1\nb2")
    with bz2.open(other, "wt") as text:
        text.write("c1\n")
    with fileinput.input([packed, other], openhook=fileinput.hook_compressed) as lines:
        for line in lines:
            print(lines.lineno(), lines.filelineno(), lines.isfirstline(), repr(line))
    for errors in ("ignore", "replace"):
        with fileinput.FileInput(plain, openhook=fileinput.hook_encoded("utf-8", errors)) as lines:
            print(list(lines))
    with fileinput.input([plain, packed], openhook=shouted) as lines:
        print(list(lines))
    for mode in ("w", "U"):
        try:
            fileinput.input([plain], mode=mode)
        except ValueError as error:
            print(error)
    try:
        fileinput.input([plain], inplace=True, openhook=fileinput.hook_compressed)
    except ValueError as error:
        print(error)
