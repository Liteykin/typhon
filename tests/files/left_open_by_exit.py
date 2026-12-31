"""`sys.exit` in a function ends the program, and its open files still get what was written to them."""

import sys
from io import BufferedWriter, FileIO


def write(path: str) -> None:
    file = BufferedWriter(FileIO(path, "w"))
    file.write(b"written in a function")
    sys.exit(3)


kept = BufferedWriter(FileIO("kept", "w"))
kept.write(b"written by a variable")
several = [BufferedWriter(FileIO("in_list", "w"))]
several[0].write(b"written by a list")
write("in_function")
