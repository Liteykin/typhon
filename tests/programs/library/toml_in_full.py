"""Every kind of value that TOML has, and everything that a document can get wrong."""

import io
import tomllib


def show(document: str) -> None:
    try:
        print(tomllib.loads(document))
    except tomllib.TOMLDecodeError as error:
        print(ascii(str(error)), error.pos, error.lineno, error.colno, ascii(error.msg))


print("== values")
for value in (
    "1", "+1", "-0", "1_000", "0x1F", "0o17", "0b101", "1.5", "1e3", "1E+3", "-1.5e-3", "1_0.2_5", "6.02e23", "1e", "1e+",
    "inf", "+inf", "-inf", "nan", "true", "false", "01", "1__0", "0x", "1.", ".5", "tru", "", "_1", "+0x1",
    "1979-05-27", "1979-05-27T07:32:00Z", "1979-05-27t07:32:00z", "1979-05-27 07:32:00.5", "1979-05-27T07:32:00.1234567-07:30",
    "1979-05-27T07:32", "1979-05-27T07:32Z", "07:32:00", "07:32", "07:32:00.25", "24:00:00", "1979-13-01", "1979-02-30T00:00:00",
    "1979-05-27T25:00:00", "1979-05-27T07:32:00+25:00", "1979-05-27 x",
    "'as \\it is'", "''", "'open", "'two\nlines'", "'''\nfirst\nsecond'''", "'''two'' quotes'''''", "'''open", "'\x01'",
    '"tab\\t \\b\\n\\f\\r\\e\\"\\\\ \\u00e9 \\U0001F600 \\x41"', '"\\u12"', '"\\ud800"', '"\\U00110000"', '"\\xg0"', '"\\q"', '"\\',
    '"open', '"two\nlines"', '"\x7f"', '""', '"""\nfirst\nsecond"""', '"""\\\n   joined \\  \n\n  here"""', '"""a\\ b"""', '"""a\\  ',
    '"""one" two"" """', '"""end"""""', '"""end""""""', '"""open""', '"""\x01"""',
    "[]", "[1, 'two', [3.0]]", "[1, 2,]", "[\n  1, # one\n  2\n]", "[1 2]", "[1", "[,]",
    "{}", "{a = 1, b.c = 2, b.d = 3}", "{a = 1,}", "{\n a = 1, # one\n}", "{a = 1 b = 2}", "{a = 1", "{a = 1, a = 2}", "{a = {b = 1}, a.c = 2}",
    "{a = 1, a.b = 2}", "{a.b = 1, a = 2}", "{a}",
):
    print(ascii(value), end=": ")
    show("x = " + value)

print("== keys and tables")
for document in (
    "", "# only a comment", "# \x01", "a = 1\r\nb = 2\r\n", "a = 1\rb = 2", "a = 1 b = 2", "a = 1 # one\n\n\tb = 2",
    'a.b."c d".\'e f\' = 1\na.b.g = 2', "a . b = 1", "a. = 1", ". = 1", "= 1", "a", "a 1", "\"a\\u0062\" = 1", "é = 1", "-_ = 1", "!",
    "a = 1\na = 2", "a = 1\na.b = 2", "a.b = 1\na = 2", "a = [1]\n[[a]]", "a = {b = 1}\na.c = 2", "a = {b = 1}\n[a.c]",
    "[a]\nb = 1\n[a.c]\nd = 2\n[c]", "[a]\n[a]", "[a.b]\n[a]\nc = 1", "[a.b]\n[a]\nb = 1", "[a]\nb.c = 1\n[a.b]", "[a]\nb.c = 1\n[a.b.d]\ne = 1",
    "[a]\nb = 1\n[a.b]", "[a.b.c]\nd = 1\n[a]\nb.c.e = 2", "[a.b]\nc = 1\n[a]\nb.d = 2",
    "[[a]]\nb = 1\n[[a]]\nb = 2\n[a.c]\nd = 3\n[[a.e]]\n[[a.e]]", "[[a]]\n[a]", "[a]\n[[a]]", "[[a.b]]\n[a]\nc = 1", "[[a]]\n[[a.b]]\n[a.b.c]",
    "a = []\n[[a.b]]", "a = 1\n[a.b]", "a = 1\n[[a.b]]", "[a", "[a]b = 1", "[[a]", "[[a]]]", "[]", "[ a . 'b c' ]\nd = 1", "[a]\n\x02",
):
    print(ascii(document), end=": ")
    show(document)

print("== files and hooks")
print(tomllib.loads("a = 1.50\nb = 2e1", parse_float=lambda text: "<" + text + ">"))
print(tomllib.load(io.BytesIO("name = 'Zoë'\r\nlines = '''a\r\nb'''".encode())))


def numbers_that_are_wrong() -> None:
    for text in (
        "a = +", "a = -x", "a = 2024-05", "a = 2024-05x01", "a = 2024-13-01", "a = 12:30", "a = 0x", "a = 0b2",
        "a = .5", "a = 1.", "a = 1e", "a = 1987-07-05 17:45", "a = 2024/05/01",
    ):
        try:
            print(tomllib.loads(text))
        except tomllib.TOMLDecodeError as error:
            print(repr(text), error)


numbers_that_are_wrong()
