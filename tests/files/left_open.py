"""Files that nobody closes, made from a raw file, still get everything that was written to them."""

import io
from io import BufferedRWPair, BufferedWriter, FileIO


def in_function() -> None:
    file = BufferedWriter(FileIO("in_function", "w"))
    file.write(b"written in a function")


def in_pair() -> None:
    pair = BufferedRWPair(FileIO("in_function"), FileIO("in_pair", "w"))
    pair.write(pair.read(7) + b" by a pair")


def taken_out() -> FileIO:
    file = BufferedWriter(FileIO("taken_out", "w"))
    file.write(b"written before")
    raw = file.detach()
    assert isinstance(raw, FileIO)
    return raw


def missing(path: str) -> None:
    try:
        BufferedWriter(FileIO(path))
    except (FileNotFoundError, io.UnsupportedOperation) as error:
        print(type(error).__name__, error)


in_function()
print(open("in_function").read())
in_pair()
print(open("in_pair").read())
raw = taken_out()
raw.write(b" and after")
del raw
print(open("taken_out").read())
missing("nowhere")
missing("in_function")

kept = BufferedWriter(FileIO("kept", "w"))
kept.write(b"written by a variable")
several = [BufferedWriter(FileIO(f"in_list_{number}", "w")) for number in range(3)]
for file in several:
    file.write(b"written by a list")
pair = BufferedRWPair(FileIO("in_function"), FileIO("pair", "w"))
pair.write(b"written by the last pair")
print("end")
