"""Dialects of `csv` as classes and as objects, whose `__init__` can change them."""
import csv
import io
from typing import Any


class Wide(csv.excel):
    delimiter = ";"

    def __init__(self, more: str) -> None:
        super().__init__()
        self.more = more


class Quoted(csv.excel):
    def __init__(self) -> None:
        self.quoting = csv.QUOTE_ALL
        super().__init__()


class Bad(csv.Dialect):
    delimiter = ";;"
    quoting = 0


out = io.StringIO()
# Python only looks at the class, so nothing is quoted by the first one.
csv.writer(out, Quoted).writerow([1, "a"])
csv.writer(out, Quoted()).writerow([1, "a"])
csv.writer(out, Wide).writerow([1, "a;b"])
csv.writer(out, Wide("x")).writerow([1, "a;b"])
for name in ("excel", "excel-tab", "unix"):
    csv.writer(out, name).writerow([1, "a b", None])
print(repr(out.getvalue()))
for make in (
    lambda: csv.writer(out, Bad), lambda: csv.writer(out, csv.Dialect), lambda: csv.writer(out, csv.Dialect())
):  # fmt: skip
    try:
        make()
    except (csv.Error, TypeError) as error:
        print(type(error).__name__, error)


def read(dialect: Any) -> None:
    print(list(csv.reader(["a,b", "c\td"], dialect)))


read("excel")
read("excel-tab")
read(csv.unix_dialect())

empty = io.StringIO()
csv.writer(empty).writerows([()])
csv.writer(empty).writerows([(1, 2), (3, 4)])
csv.writer(empty).writerows([[], [1]])
csv.writer(empty).writerow(())
csv.writer(empty).writerows([])
print(repr(empty.getvalue()))
