"""Mistakes in patterns for `re`, each marked in the text, and groups that don't exist."""

import re
from re import I, compile

re.compile("(a")
re.compile(r"\d+(?P<year>\d{4}")
re.match("tab\t[z-a]", "x")
re.search(r"é(?P<1>a)", "x")
re.findall("a**", "x", re.I | re.M)
re.sub("""
    (?q)""", "", "x", flags=re.VERBOSE)
re.split("a" "(b", "x")
re.compile("(?<=a+)b")
compile(r"\N{EM DASH}", I)
DATE = re.compile(r"(?P<year>\d+)-(\d+)?")
if found := DATE.match("2026-1"):
    print(found.group(3))
    print(found.group("month"))
    year: int = found.group(1)
    month: str = found.group(2)
    print(found.groups() + 1)
plain = re.match("a", "a")
print(plain.group())
if plain:
    print(plain[1])


def every(m: re.Match[str]) -> str:
    print(m.groups())
    return m.group(1)
