# Only on Unix: Windows doesn't open folders like files.
"""Files that are opened by their number, and how they are cut off."""

import os
import sys
import tempfile

folder = tempfile.mkdtemp()
for n in (99, -1):
    try:
        open(n, "r")
    except Exception as e: print(type(e).__name__, e)
    try:
        open(n, "rb")
    except Exception as e: print(type(e).__name__, e)
f = os.open(".", os.O_RDONLY)
try: open(f)
except Exception as e: print(type(e).__name__, e)
path = os.path.join(folder, "x.txt")
fd = os.open(path, os.O_RDWR | os.O_CREAT | os.O_TRUNC)
print(fd)
with open(fd, "w+") as g:
    print(g)
    g.write("hello world"); print(g.truncate(5)); g.seek(0); print(g.read(), g.truncate(), g.tell())
with open(path, "rb+") as h:
    print(repr(h).replace(folder, "F"), h.read(2), h.truncate(), h.read(), h.tell())
    h.write(b"abc"); print(h.truncate(4), h.tell())
try: h.truncate()
except Exception as e: print(type(e).__name__, e)
try: g.truncate()
except Exception as e: print(type(e).__name__, e)
with open(path, "r") as g:
    try: g.truncate()
    except Exception as e: print(type(e).__name__, e)
with open(path, "r+") as g:
    try: g.truncate(-1)
    except Exception as e: print(type(e).__name__, e)
    print(os.fdopen(os.dup(g.fileno()), "rb"))
with open(path, "w+") as g:
    g.write("one\ntwo\nthree\n" * 1000)
    g.seek(0)
    print(repr(g.readline()), g.truncate(), len(g.read()), g.tell(), g.truncate(7), g.read(3), os.path.getsize(path), g.truncate(12))
    g.seek(0)
    print(repr(g.read()))
with open(path, "wb") as w:
    print(w.write(b"abcdef"), w.truncate(), w.truncate(3), w.tell(), w.write(b"x"), w.truncate(None))
print(open(path, "rb").read())
print(open(0).read(), end="")
os.remove(path)
os.rmdir(folder)
print(len(sys.argv))
