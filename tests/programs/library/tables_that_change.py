"""A reader and a writer of `csv` see what happens to the lists that they got."""
import csv
import io

lines = ["a,b", "c,d"]
reader = csv.reader(lines)
print(next(reader))
lines.append("e,f")
print(list(reader), reader.line_num)
lines.append("g,h")
print(list(reader))

rows = ["x,y", "1,2"]
table = csv.DictReader(rows)
print(next(table))
rows.append("3,4")
print(list(table), table.fieldnames)

out = io.StringIO()
names = ["a", "b"]
writer = csv.DictWriter(out, names)
writer.writeheader()
names.append("c")
writer.writerow({"a": 1, "b": 2, "c": 3})
writer.fieldnames = ["c", "a"]
writer.writerow({"a": 1, "c": 3})
print(out.getvalue(), names)

other = csv.DictWriter(out, ("p", "q"))
other.writerow({"q": 5})
other.fieldnames = names
names.append("p")
other.writeheader()
print(out.getvalue().splitlines()[3:])

table = csv.DictReader(["1,2", "3,4"], {"p": 0, "q": 0}.keys())
print(next(table))
table.fieldnames = names
names[0] = "first"
del names[2:]
print(next(table), table.fieldnames)
