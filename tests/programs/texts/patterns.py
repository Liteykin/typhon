"""`re` for ordinary work: tokens, dates, headers, and the complaint about a damaged pattern."""

import re
from dataclasses import dataclass

TOKEN = re.compile(r"\s*(?:(?P<number>\d+)|(?P<name>[A-Za-z_]\w*)|(.))")
DATE = re.compile(r"(\d{4})-(\d\d)-(\d\d)")
HEADER = re.compile(r"""
    ^(?P<key>[^:]+)   # the name
    :\s*
    (?P<value>.*)$
""", re.VERBOSE | re.MULTILINE)


def tokens(text: str) -> list[str]:
    found: list[str] = []
    for m in TOKEN.finditer(text):
        number = m.group("number")
        if number is not None:
            found.append("#" + number)
        elif m.group("name"):
            found.append(m.group("name") or "?")
        else:
            found.append(m.group(3) or "")
    return found


def day(text: str) -> tuple[int, int, int] | None:
    if m := DATE.fullmatch(text):
        year, month, day = m.groups()
        return int(year), int(m.group(2)), int(m[3])
    return None


def kind(line: str) -> str:
    m = re.match(r"def (\w+)", line)
    if m:
        return "def " + m.group(1)
    elif m := re.match(r"class (\w+)(\(.*\))?", line):
        return m.group(1) + (m.group(2) or "()")
    m = re.search("#(.*)", line)
    if m is None:
        return "nothing"
    return m[1].strip()


def first(m: re.Match[str] | None) -> str | None:
    return m.group(1) if m else None


def upper(m: re.Match[str]) -> str:
    return m.group().upper()


print(tokens("x1 = 42 + _y"))
print(day("2026-12-28"), day("today"))
print([kind(line) for line in ["def main():", "class A(B):", "class C:", "x = 1 # one ", "pass"]])
print(first(re.search(r"(b+)", "abbb")), first(None))
print({m["key"]: m["value"] for m in HEADER.finditer("Host: example\nAccept: *")})
print([m.groupdict() for m in HEADER.finditer("Host: example\nAccept: *")])
print(re.sub("[aeiou]", upper, "education"), re.sub(r"(?P<a>\w)(?P<b>\w)", r"\g<b>\g<a>", "abcd"))
print(re.sub(r"(\w+) (\w+)", lambda m: m.group(2) + " " + m.group(1), "hello world"))
print([a + b for a, b in re.findall(r"(\w)(\d)?", "a1 b")], re.split(r"(,)", "a,b"), re.split("(,)|;", "a,b;c"))
names = [m.group(1) for m in re.finditer(r"(\w+)=", "a=1 bc=2")]
print(names, re.I, re.I | re.M, re.compile("a", re.I).flags, re.escape("a.b*c d"))
m = re.search("l+", "hello")
assert m is not None
print(m, m.re, m.string, m.pos, m.endpos, m.start(), m.end(), bool(m), m.expand(r"<\g<0>>"))
for name, pattern in {"int": re.compile(r"\d+"), "word": re.compile(r"[a-z]+")}.items():
    print(name, pattern.findall("ab 12 cd"))
try:
    re.compile("(" + "a")
except re.error as error:
    print(error, error.pos)
WORDS: dict[str, re.Pattern[str]] = {}
WORDS["x"] = re.compile("x+")
print(WORDS["x"].sub("y", "axxa"), re.match("a|b", "b", flags=re.I) is not None, re.fullmatch("a", "ab"))
print(re.sub("a", "b", "aaa", count=2), re.subn("a", "\\\\", "aba"))
n = re.match("(a)(b)?", "a")
assert n
print(n.groups("-"), n.group(1, 2), n.groups())

# The runtime reads these.
for text in ["a{2,1}", "(?P<x>a)(?P<x>b)", "[b-a]", "(?z)", "a\\", "(?<=a*)b", "\\8", "(a", "a)"]:
    try:
        print(re.compile(text))
    except re.PatternError as problem:
        print(problem, problem.msg, problem.pos)
for template in ["\\2", "\\g<x", "\\g<0>\\x", "\\", "\\1\\n\\061"]:
    try:
        print(repr(re.sub("(a)", template, "cab")))
    except re.PatternError as problem:
        print(problem)
try:
    re.sub("(a)", "\\g<b>", "cab")
except IndexError as wrong:
    print(wrong)
letters = "Straße ΣΑΣ ſ K İ ﬅ"
for text in ["ß", "σ", "s", "k", "i", "[à-ÿ]", "ﬆ", "[^a-zα-ω]"]:
    print(text, re.findall(text, letters, re.IGNORECASE), re.findall(text, letters, re.I | re.A))
deep = re.fullmatch(r"(?:(a)|(b))*", "ab" * 100000)
print(deep.span() if deep else None, re.search(r"(?:a|b)*c", "ab" * 300))
