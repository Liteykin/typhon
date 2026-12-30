"""`csv.reader` of a generator that prints."""

import csv
from collections.abc import Iterator


def lines() -> Iterator[str]:
    for i in range(3):
        print("line", i)
        yield f"{i},x"


for row in csv.reader(lines()):
    print(row)
