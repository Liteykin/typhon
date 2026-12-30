"""Files with bytes from `open`, `BytesIO` and `sys.argv`."""

import io
import sys


def copy(a, b):
    b.write(a.read())


def lines(f):
    return [line.strip() for line in f]


def size(path):
    with open(path, "rb") as f:
        return len(f.read())


out = io.BytesIO()
copy(io.BytesIO(b"a \n b"), out)
print(out.getvalue(), lines(io.BytesIO(b"x \ny")))
print(size(sys.argv[0]) > 0)
