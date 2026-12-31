# Only on Unix: Windows doesn't delete open files or the current folder.
"""`sys.stdout` as text over its own bytes."""

import io, os, sys, tempfile

folder = tempfile.mkdtemp()
os.chdir(folder)
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
print("hé")
print("to err", file=sys.stderr)
from io import TextIOWrapper as T
print(isinstance(sys.stdout, T), sys.stdout.closed)
for line in io.TextIOWrapper(sys.stdin.buffer):
    print(line)


def f(x: io.TextIOWrapper) -> None:
    print(x.encoding)


with open("x.txt", "w") as g:
    f(g)
    g.write("a" * 5)
f(io.TextIOWrapper(io.BytesIO()))
with open("x.txt", "rb") as g2, io.TextIOWrapper(g2) as t:
    print(t.read(), t)
    print(g2.closed)
with open("x.txt", "ab", 0) as out:
    out.write(b"x")
    print(open("x.txt").read())
os.remove("x.txt")
os.rmdir(folder)
