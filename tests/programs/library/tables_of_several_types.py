"""Rows of a table that have different types, like a line of names above numbers."""
import csv
import io

out = io.StringIO()
table = csv.writer(out, lineterminator="\n")
table.writerows([["name", "size"], [1, 2], [2.5, None], ("a", 3)])
table.writerows([[1, 2], [3, 4]])
table.writerows([(1, "x"), (2, "y,z")])
table.writerows(["ab", "c"])
print(table.writerow(["one", 1, None, True]), table.writerow([1, 2]), table.writerow([]))
print(out.getvalue())

names = csv.DictWriter(out := io.StringIO(), ["a", "b"], lineterminator="\n")
names.writeheader()
names.writerows([{"a": 1, "b": 2}, {"a": 3, "b": 4}])
print(names.writerow({"a": 1, "b": "text"}))
print(out.getvalue())
