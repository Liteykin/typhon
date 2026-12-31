"""`re.RegexFlag` with its operators, patterns with flags, and `re.Scanner`."""
import re
from re import RegexFlag


def flags() -> None:
    for x in (RegexFlag(0), RegexFlag(1), RegexFlag(2), RegexFlag(3), RegexFlag(10), RegexFlag(1034), ~re.I,
              ~(re.I | re.M), re.I ^ re.M, ~RegexFlag(1024)):
        print(repr(x), str(x), x.value, x.name, len(x), list(x), int(x), f"{x}", bool(x))
    print(re.I | 8, 8 | re.I, re.I & 10, 10 & re.I, re.I ^ 3, 3 ^ re.I, re.I == 2, re.I == re.M, re.I in (re.I | re.M))
    print(hash(re.I), re.DEBUG, re.L, re.LOCALE, re.M in re.I, hex(re.X))


def patterns() -> None:
    print(re.prefixmatch("a+", "aab"), re.compile("b").prefixmatch("ab"))
    given = re.I | re.S
    print(re.compile("a.b", given).search("xA\nB"), re.compile("a", given).flags)
    print(re.compile("a.b", re.IGNORECASE | re.DOTALL), re.compile("a", 0).flags, re.compile("a", RegexFlag(1026)))
    for text, wanted in (("a", re.L), ("a", re.A | re.U)):
        try:
            re.compile(text, wanted)
        except ValueError as error:
            print(error)


def number(scanner: re.Scanner, token: str) -> int:
    return int(token)


def word(scanner: re.Scanner, token: str) -> str:
    found = scanner.match
    return token.upper() if found is not None and found.start() > 5 else token


def nothing(scanner: re.Scanner, token: str) -> None:
    print("skipped", token)


def scanners() -> None:
    scanner = re.Scanner([(r"[0-9]+", number), (r"[a-z_]+", word), (r"[,.]+", nothing), (r"\s+", None)])
    print(scanner.scan("45 pigeons, 23 cows, 11 spiders."))
    print(scanner.scan("a pigeon! 5"))
    print(re.Scanner([("[a-z]+", word)], re.I).scan("ABcd1"), re.Scanner([("x*", word)]).scan("y"))
    try:
        re.Scanner([])
    except RuntimeError as error:
        print(error)


flags()
patterns()
scanners()
