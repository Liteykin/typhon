"""Tables as text: every state of a reader, every way to quote, and what a dialect refuses."""

import csv
import io
from typing import Callable


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (csv.Error, TypeError, ValueError, StopIteration) as error:
        return f"{type(error).__name__}: {error}"


print("== dialects")
lines = ["a,b\n"]
print(said(lambda: csv.reader(lines, "nothing")), said(lambda: csv.reader(lines, delimiter="::")), said(lambda: csv.reader(lines, delimiter="")))
print(said(lambda: csv.reader(lines, quotechar="''")), said(lambda: csv.reader(lines, escapechar="")), said(lambda: csv.reader(lines, quoting=9)))
print(said(lambda: csv.reader(lines, quotechar=None, quoting=csv.QUOTE_ALL)), said(lambda: csv.reader(lines, delimiter="\n")))
print(said(lambda: csv.reader(lines, quotechar=" ", skipinitialspace=True)), said(lambda: csv.reader(lines, escapechar="\r")))
print(said(lambda: csv.reader(lines, quotechar=",")), said(lambda: csv.reader(lines, escapechar='"')), said(lambda: csv.reader(lines, delimiter="\\", escapechar="\\")))
print(said(lambda: csv.writer(io.StringIO(), lineterminator=";", delimiter=";")), said(lambda: csv.writer(io.StringIO(), lineterminator='x"')))
print(next(csv.reader(["a\tb"], "excel-tab")), next(csv.reader(["a|b"], delimiter="|", quotechar=None)), next(csv.reader(lines, "unix")))


def rows(text: str, **options: str) -> str:
    """The rows of a text, line by line."""
    found: list[list[str]] = []
    quote, escape = options.get("quotechar", '"'), options.get("escapechar")
    reader = csv.reader(io.StringIO(text, newline=""), delimiter=options.get("delimiter", ","), quotechar=quote, escapechar=escape,
                        doublequote="single" not in options, skipinitialspace="skip" in options, strict="strict" in options,
                        quoting=csv.QUOTE_NONE if "none" in options else csv.QUOTE_MINIMAL)
    try:
        for row in reader:
            found.append(row)
    except csv.Error as error:
        return f"{found} {reader.line_num} {error}"
    return f"{found} {reader.line_num}"


print("== reading")
for text in (
    'a,"b","c ""d"" e"\n', '"a\nb",c\n\nd', 'a"b,"c"d,"e" \n', '"a', '"a\n', '"a,b\r\nc",d\r\n', "a\rb\r", "a\r\nb,\r\n,\r\n", '""\n"",\n,""', " a, b\n", "a\n\r\n\rb",
    '"a""', '"a"\r"b"', 'x"y"z\n',
):
    print(ascii(text), rows(text), rows(text, strict="yes"), rows(text, single="yes"), rows(text, none="yes"), sep="\n  ")
for text in ("a\\,b,c\n", '"a\\"b",c\\\n', "a\\\nb,c\n", '"x\\\ny\\', "\\", "\\\\,\\a", '"a\\\r\nb"\n', "a\\\r\nb\n", "a\\", '"a"\\,b'):
    print(ascii(text), rows(text, escapechar="\\"), rows(text, escapechar="\\", strict="yes"), rows(text, escapechar="\\", none="yes"), sep="\n  ")
for text in ("a,  b,   \n", ' "a", "b , c" ,d\n', "  \n", "   x"):
    print(ascii(text), rows(text, skip="yes"), rows(text, skip="yes", delimiter=" "), sep="\n  ")
print(rows("a" * 131073), rows('"' + "a" * 131073 + '"')[:60], len(next(csv.reader(['"' + "a" * 131072 + '"']))[0]))
several = csv.reader(["a,b\n", '"c\n', 'd"\n', "e\nf\n"])
print(next(several), next(several), several.line_num, said(lambda: next(several)), said(lambda: next(several)), several.line_num)

print("== writing")
values = [["a", "b c"], ["", "x"], [""], [], ['say "hi"', "a,b"], ["line\nbreak", "\r"], ["\\", "'"], [" ", "  y"]]
for quoting in (csv.QUOTE_MINIMAL, csv.QUOTE_ALL, csv.QUOTE_NONNUMERIC, csv.QUOTE_NONE, csv.QUOTE_STRINGS, csv.QUOTE_NOTNULL):
    for escape in (None, "\\"):
        for doubles in (True, False):
            out = io.StringIO()
            writer = csv.writer(out, quoting=quoting, escapechar=escape, doublequote=doubles, lineterminator="\n")
            answers = [f"{row}: {said(lambda: writer.writerow(row))}" for row in values]
            print(quoting, escape, doubles, repr(out.getvalue()), [answer for answer in answers if "Error" in answer])
    out = io.StringIO()
    mixed = csv.writer(out, "unix", quoting=quoting, delimiter=";", quotechar="'")
    print(said(lambda: mixed.writerow([1, 2.5, None, "s", True])), said(lambda: mixed.writerow([None])), said(lambda: mixed.writerow((None, ""))), repr(out.getvalue()))
    spaced = csv.writer(out, delimiter=" ", skipinitialspace=True, quoting=quoting)
    print(said(lambda: spaced.writerow(["a", "", "b"])), said(lambda: spaced.writerow([None, 1])), repr(out.getvalue()[-12:]))
out = io.StringIO()
print(csv.writer(out).writerows([(1, 2), (3, 4)]), csv.writer(out, "excel-tab").writerow("ab"), repr(out.getvalue()))

print("== rows as dictionaries")
people = csv.DictReader(["name,age\n", "\n", "Ann,3\n", "Bo\n"], restval="?")
print(people.line_num, people.fieldnames, people.line_num, next(people), people.line_num, next(people), said(lambda: next(people)))
people = csv.DictReader(io.StringIO("Ann;3\n"), ["who", "old"], delimiter=";")
people.fieldnames = ["x", "y"]
print(people.fieldnames, list(people), people.dialect == "excel", said(lambda: csv.DictReader([""]).fieldnames), csv.DictReader(list[str]()).fieldnames)
print(said(lambda: list(csv.DictReader(list[str]()))))
out = io.StringIO()
table = csv.DictWriter(out, ["b", "a"], restval="-", extrasaction="IGNORE", lineterminator="|")
print(table.writeheader(), table.writerow({"a": 1, "c": 2}), table.writerows([{"a": 3, "b": 4}]), out.getvalue())
table = csv.DictWriter(out, ["b"], quoting=csv.QUOTE_NOTNULL, restval=None)
print(said(lambda: table.writerow({"x": 1, "b": 2})), said(lambda: table.writerow({})), said(lambda: csv.DictWriter(out, ["a"], extrasaction="keep")))
