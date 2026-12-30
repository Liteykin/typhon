"""`csv` with every way of quoting, damaged rows, and dictionaries."""

import csv
import io
import tempfile
from pathlib import Path
from typing import Any

rows: list[list[str | int | float | None | bool]] = [
    ["a", 1, 2.5, None, True], ['q"x', "x,y", " s ", "l\nm", ""], [None], [""], []
]
for quoting in (
    csv.QUOTE_MINIMAL, csv.QUOTE_ALL, csv.QUOTE_NONNUMERIC, csv.QUOTE_STRINGS, csv.QUOTE_NOTNULL, csv.QUOTE_NONE
):
    for row in rows:
        out = io.StringIO()
        try:
            print(csv.writer(out, quoting=quoting).writerow(row), end=" ")
        except csv.Error as e:
            print("Error", e, end=" ")
        print(repr(out.getvalue()))
        out = io.StringIO()
        try:
            print(
                csv.writer(
                    out, quoting=quoting, escapechar="\\", delimiter=";", quotechar="'", lineterminator="\n"
                ).writerow(row),
                repr(out.getvalue()),
            )
        except csv.Error as e:
            print("Error", e)
for text in ("a,b\n1,2\n", 'a,"b\nc",d\n', '"a""b",c', "x;y\n", "\n\na\n", 'a "b" c,"d" e\n', "a,\n,b"):
    print(
        list(csv.reader(io.StringIO(text))),
        list(csv.reader(text.splitlines(True))),
        list(csv.reader(text.splitlines(), delimiter=";")),
    )
r = csv.reader(["h1,h2", "1,2", "3,4"])
header = next(r)
print(header, r.line_num)
for a, b in r:
    print(int(a) + int(b), r.line_num)
path = Path(tempfile.mkdtemp()) / "people.csv"
with open(path, "w", newline="") as f:
    w = csv.DictWriter(f, ["name", "age"], extrasaction="ignore", restval="?")
    w.writeheader()
    w.writerows([{"name": "Ann", "age": "3"}, {"name": "Bob"}, {"name": "C", "age": "1", "z": "0"}])
    people: list[dict[str, Any]] = [{"name": "D", "age": 5}, {"name": None, "age": 2.5}]
    w.writerows(people)
with path.open(newline="") as f:
    reader = csv.DictReader(f)
    print(reader.fieldnames)
    for row2 in reader:
        print(row2, reader.line_num)
with open(path, newline="") as f:
    total = {row3["name"]: row3["age"] for row3 in csv.DictReader(f)}
print(total)
try:
    csv.DictWriter(io.StringIO(), ["a"]).writerow({"a": 1, "b": 2})
except ValueError as e:
    print(e)
with open(path, newline="") as f:
    rows4 = [r4 for r4 in csv.reader(f, quoting=csv.QUOTE_NONE)]
print(len(rows4), rows4[0])
print(list(csv.reader(("a,b", "c,d"))))
with open(path, "w", newline="") as f:
    writer = csv.writer(f)
    writer.writerow(("name", "n"))
    writer.writerows((x, i) for i, x in enumerate("abc"))
    writer.writerows({"k": 1, "l": 2}.items())
print(path.read_text())
path.unlink()
path.parent.rmdir()
