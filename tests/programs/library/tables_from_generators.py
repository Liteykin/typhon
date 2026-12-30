"""`csv` that reads from generators and lists, and leaves the rest of a file to others."""

import csv, io, sys
from collections.abc import Iterator


def few(n: int) -> Iterator[list[int]]:
    for i in range(n):
        yield [i, i * 2]


f = io.StringIO("# note\na,b\n\n1,2\n")
for row in csv.reader(line for line in f if not line.startswith("#")):
    print(row)
for d in csv.DictReader([line.strip() for line in ["a,b", "1,2"]]):
    print(d)
w = csv.writer(sys.stdout)
w.writerows(few(3))
w.writerows([str(i), i] for i in range(2))
w.writerow(i * i for i in range(4))
f = io.StringIO("a,b\n1,2\nrest of\nthe text\n")
r = csv.reader(f)
print(next(r), next(r), r.line_num)
print(repr(f.read()), list(r))
f = io.StringIO("a,b\n1,2\nrest of\nthe text\n")
reader = csv.DictReader(f)
print(next(reader), repr(f.readline()), reader.fieldnames, reader.line_num)
