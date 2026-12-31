"""Tables without a dialect, next to dialects with a name that a program changes."""
import csv
import io
import sys

# A changed "excel" counts where somebody names it, and for `DictReader`.
print(csv.list_dialects())
csv.register_dialect("excel", delimiter=";")
print(list(csv.reader(["a;b,c"])), list(csv.reader(["a;b,c"], "excel")), list(csv.DictReader(io.StringIO("a;b\n1;2\n"))))
csv.unregister_dialect("excel")
print(csv.list_dialects(), list(csv.reader(["a,b"])))
try:
    csv.get_dialect("excel")
except csv.Error as error:
    print(error)
csv.writer(sys.stdout).writerow(["a", 1, None, "x,y"])
csv.writer(sys.stdout, "unix").writerows([["a", 1], ["b", 2]])
file = io.StringIO()
csv.writer(file, "excel-tab").writerow(["a", 1])
print(repr(file.getvalue()), csv.reader(["a"]).dialect.delimiter, repr(csv.writer(file).dialect.lineterminator))
print(sum(int(row[0]) for row in csv.reader(line for line in ["1,2", "3,4"])))
