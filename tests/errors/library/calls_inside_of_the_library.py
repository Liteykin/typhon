"""What goes wrong inside of the library is shown where the program calls it."""
import csv
import io
from fractions import Fraction

table = csv.writer(io.StringIO())
table.writerows([1, 2])
print(Fraction("a", 2))
names = csv.DictWriter(io.StringIO(), ["a"])
names.writerows([{"a": 1}, {"a": "text"}])
