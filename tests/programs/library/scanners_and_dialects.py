"""Tokens of a `Scanner`, bits of flags without a name, and rows after an escaped line end."""
import base64
import csv
import re


def show(scanner: re.Scanner, token: str) -> str:
    return token


for phrase, flags, text in ((r"\w+", 0, "aé"), ("é", int(re.I), "É"), ("é", int(re.I | re.U), "É"),
                            (r"\w+", int(re.U), "aéb c"), (r"\w+", int(re.A), "aé"), ("[a-z]+", int(re.I), "aBc1"),
                            (r"a\sb|.", int(re.S), "a\u2003b\n"), ("K", int(re.I), "\u212a")):
    print(phrase, flags, re.Scanner([(phrase, show)], flags).scan(text))
for phrase in ("(a)", r"(a)\1", "(?P<x>a)|b"):
    try:
        print(re.Scanner([("(?:b)", show), (phrase, show)]).scan("baa"))
    except ValueError as error:
        print(error)

for number in (0, 1, 2, 1024, 1026, 513, -1, -2, -3, -512, -513, -1025, -5000):
    flag = re.RegexFlag(number)
    print(number, repr(flag), flag.value, repr(~flag), (~flag).value, flag.name, repr(flag | 4096))
print(re.compile("a", 1024 | 2), re.compile("a", 1024), re.compile("a", re.I | re.M))

for lines in (["a\\\nb", "c"], ["a\\\nb\n", "c"], ["a\\\n", "b"], ["a,\\\nb,c\\\n", "d,e"], ["a\\\n,b"],
              ['a\\\n"b"', "c"], ["\\\n"]):
    for strict in (False, True):
        try:
            print(lines, strict, list(csv.reader(lines, escapechar="\\", strict=strict)))
        except csv.Error as error:
            print(lines, strict, error)

print(csv.Dialect.delimiter, csv.Dialect.quotechar, csv.Dialect.escapechar, csv.Dialect.doublequote,
      csv.Dialect.skipinitialspace, csv.Dialect.lineterminator, csv.Dialect.quoting)
print(csv.excel.delimiter, repr(csv.excel.lineterminator), csv.excel.quoting, csv.excel_tab.delimiter == "\t",
      csv.unix_dialect.quoting, csv.unix_dialect.doublequote, csv.excel.skipinitialspace, csv.excel.escapechar)


class Bare(csv.Dialect):
    quotechar = "'"


class NoLines(csv.Dialect):
    delimiter = ";"


class NoQuoting(csv.Dialect):
    delimiter = ";"
    lineterminator = "\n"


class Whole(NoQuoting):
    quoting = csv.QUOTE_MINIMAL
    quotechar = "'"


print(Bare.delimiter, Bare.quotechar, Whole.delimiter, Whole.quoting)
for dialect in (Bare, NoLines, NoQuoting, Whole):
    try:
        print(list(csv.reader(["a;'b;c'"], dialect)), dialect().delimiter)
    except (TypeError, csv.Error) as error:
        print(type(error).__name__, error)
for delimiter, quotechar, escapechar, end in ((" ", '"', " ", "\r\n"), (",", ",", "\\", ","), (",", '"', '"', "x\""),
                                              ("\n", "\n", None, "\n"), (",", "x", "x", ","), (",", "a", "a", "b"),
                                              (",", "a", "b", "ab")):
    try:
        print(next(csv.reader(["a"], delimiter=delimiter, quotechar=quotechar, escapechar=escapechar,
                              lineterminator=end)))
    except ValueError as error:
        print(error)

print(csv.Sniffer().has_header("abc\x0c,1\nabcd,1\nefgh,2\n"),
      csv.Sniffer().has_header("name,size\na\x1c,1\nb\x85,2\n"), csv.Sniffer().has_header("name,size\r\na,1\r\nb,2"))
try:
    print(csv.Sniffer().has_header("name,size\ra,1\rb,2\r"))
except csv.Error as error:
    print(error)

print(base64.a85decode(b"+<VdL", foldspaces=True, canonical=True),
      base64.a85decode(b"y", foldspaces=True, canonical=True), base64.a85decode(b"+<VdL", canonical=True))
