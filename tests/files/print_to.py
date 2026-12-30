"""Everything that `print` can write to."""

import sys
from io import StringIO
from typing import TextIO


class Log:
    def __init__(self) -> None:
        self.parts: list[str] = []
        self.flushed = 0

    def write(self, text: str) -> int:
        self.parts.append(text)
        return len(text)

    def flush(self) -> None:
        self.flushed += 1


log = Log()
print("a", 1, 2.5, [1, 2], None, file=log)
print(file=log, end="")
print("x", "y", sep="", end="", file=log, flush=True)
print(log.parts, log.flushed)


def report(out: TextIO, name: str) -> None:
    print("report", name, file=out)
    out.write("more\n")


report(sys.stdout, "out")
report(sys.stderr, "err")
memory = StringIO()
report(memory, "text")
print(repr(memory.getvalue()))
with open("r.txt", "w") as f:
    report(f, "file")
    print("nested", end="", file=f)
print(open("r.txt").read())

s = StringIO("one\ntwo\nthree")
print(s.readline(), s.read(2), s.tell(), s.readlines(), s.read(), s.tell())
s.seek(1)
s.write("NE")
print(s.getvalue(), s.tell())
s.seek(0, 2)
s.write("!")
s.seek(20)
s.write("far")
print(repr(s.getvalue()))
s.seek(4)
print(s.truncate(), s.getvalue())
s.seek(0)
for line in s:
    print("line", repr(line))
s.close()
try:
    s.read()
except ValueError as e:
    print(e)
