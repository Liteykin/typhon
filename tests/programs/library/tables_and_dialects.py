"""Dialects of tables: own ones, registered ones, and guessed ones."""

import csv
import io


class Semicolons(csv.excel):
    delimiter = ";"


class Quoted(csv.Dialect):
    delimiter = "|"
    quotechar = "'"
    escapechar = "\\"
    doublequote = False
    skipinitialspace = True
    lineterminator = "\n"
    quoting = csv.QUOTE_ALL


class TooLong(csv.excel):
    delimiter = "::"


class Unfinished(csv.Dialect):
    delimiter = ";"


print(csv.list_dialects())
print(list(csv.reader(["a;b", "1;'2'"], Semicolons)), list(csv.reader(["a;b"], Semicolons())))
print(list(csv.reader(["'a'| 'b\\'c'", "d|e"], dialect=Quoted)), list(csv.reader(["a\tb"], csv.excel_tab)))
for made in (Quoted, Semicolons, csv.excel, csv.excel_tab, csv.unix_dialect):
    out = io.StringIO()
    writer = csv.writer(out, made)
    writer.writerow(["a", "b;c", "d'e", 1, None])
    writer.writerow(['"', "\t", ",|"]) if made is not Quoted else 0
    print(repr(out.getvalue()), writer.dialect.quoting, repr(writer.dialect.lineterminator))
row = csv.DictReader(["a;b", "1;2"], dialect=Semicolons)
print(next(row), row.fieldnames, row.line_num, row.reader.line_num)

csv.register_dialect("pipes", delimiter="|", quoting=csv.QUOTE_NONE, escapechar="/")
csv.register_dialect("semicolons", Semicolons, quotechar="'")
csv.register_dialect("both", "pipes", skipinitialspace=True)
print(csv.list_dialects(), list(csv.reader(["a|b/|c"], "pipes")), list(csv.reader(["'a;b';c"], "semicolons")))
both = csv.get_dialect("both")
print(both.delimiter, both.quotechar, both.escapechar, both.doublequote, both.skipinitialspace, both.quoting,
      both.strict)
print(list(csv.reader(["a| b"], both, strict=True)), list(csv.reader(["a, b"], both, delimiter=",")))
csv.unregister_dialect("pipes")
print(csv.list_dialects())

for number in range(9):
    try:
        match number:
            case 0:
                csv.get_dialect("pipes")
            case 1:
                csv.unregister_dialect("pipes")
            case 2:
                TooLong()
            case 3:
                csv.reader([], TooLong)
            case 4:
                Unfinished()
            case 5:
                csv.reader([], Unfinished)
            case 6:
                csv.Dialect()
            case 7:
                csv.reader([], "nothing")
            case _:
                csv.register_dialect("wrong", quotechar=None, quoting=csv.QUOTE_ALL)
    except (TypeError, csv.Error) as error:
        print(number, type(error).__name__, error)

print(csv.field_size_limit(), csv.field_size_limit(5), csv.field_size_limit())
try:
    print(list(csv.reader(["abcde,f", "abcdef"])))
except csv.Error as error:
    print(error)
print(csv.field_size_limit(1000))

samples = [
    "a,b,c\n1,2,3\n4,5,6\n", "a;b\n'x';'y'\n", "a\tb\r\n1\t2\r\n", "name|age\nbob|3\n", "'a', 'b'\n'c', 'd'\n",
    '"a b","c"\n',
    "a b c\nd e f\n", "abc\ndef\n", "x:y\n1:2\n", '"a";"b""c"\n1;2\n', "", "one,two;x\n1,2;3\n", "'only'\n'quotes'\n",
    "k=v\nk=w\n" * 12, "a,b\n" * 11 + "c\n", "Name,Size\nx,10\nyy,20\nzzz,30\n", "ab,cd\nef,gh\nij,kl\n",
    "id;t\n1;'a, b'\n",
]  # fmt: skip
sniffer = csv.Sniffer()
for sample in samples:
    for delimiters in (None, ";|"):
        try:
            found = sniffer.sniff(sample, delimiters)
            print(repr(found.delimiter), found.quotechar, found.doublequote, bool(found.skipinitialspace),
                  found.quoting)
            print(list(csv.reader(sample.splitlines(), found))[:3])
        except (csv.Error, ValueError) as error:
            print(type(error).__name__, error)
    try:
        print(sniffer.has_header(sample))
    except (csv.Error, ValueError) as error:
        print(type(error).__name__, error)
sniffer.preferred = ["=", "k"]
print(sniffer.preferred, sniffer.sniff("k=v\nk=w\n").delimiter)
print(csv.DictWriter(io.StringIO(), ["a", "b"], dialect=Quoted).fieldnames)
