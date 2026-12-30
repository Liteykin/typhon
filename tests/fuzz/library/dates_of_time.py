import sys
import time
from random import Random

numbers = Random(int(sys.argv[1]))
LETTERS = "aAbBcCdDeFGgHIjklmMnprRStTuUVwWxXyYzZ%"
PARSED = ["%Y", "%y", "%m", "%d", "%b", "%B", "%a", "%A", "%H", "%I", "%M", "%S", "%p", "%j", "%U", "%W", "%w", "%u", "%z", "%Z", "%F", "%T", "%D", "%G", "%V", "-", " ", "/", "x"]


def format() -> str:
    parts: list[str] = []
    for _ in range(numbers.randrange(1, 9)):
        letter = numbers.choice(LETTERS)
        flag = numbers.choice(["-", "_", "0"]) if letter in "deHIjklmMSUVW" and numbers.random() < 0.2 else ""
        parts.append("%" + flag + letter + numbers.choice(["", " ", "-", "é"]))
    return "".join(parts)


def number(low: int, high: int) -> int:
    return numbers.choice([low, high, low - 1, high + 1]) if numbers.random() < 0.02 else numbers.randrange(low, high + 1)


for _ in range(1500):
    seconds = numbers.choice([numbers.randrange(4_000_000_000), numbers.randrange(-60_000_000_000, 200_000_000_000), numbers.random() * 1e9])
    shown = format()
    a, b = time.gmtime(seconds), time.localtime(seconds)
    print(seconds, a, b, b.tm_zone, b.tm_gmtoff, repr(shown), repr(time.strftime(shown, a)), repr(time.strftime(shown, b)))
    print(time.mktime(b) if 0 < seconds < 4_000_000_000 else "", time.asctime(a), time.ctime(seconds))
    parts = (
        numbers.choice([2024, numbers.randrange(0, 12000)]), number(0, 12), number(0, 31), number(0, 23), number(0, 59), number(0, 61),
        number(-1, 6), number(0, 366), number(-1, 1),
    )
    try:
        # The zone would depend on what the system was asked before.
        print(parts, repr(time.strftime(shown.replace("Z", "p"), parts)), time.asctime(parts))
    except ValueError as error:
        print(parts, error)
    parts = (numbers.randrange(1971, 2037), numbers.randrange(-20, 30), numbers.randrange(-500, 500), numbers.randrange(-50, 50), 30, 70, 0, 0, -1)
    print(parts, time.mktime(parts))
    wanted = "".join([numbers.choice(PARSED) for _ in range(numbers.randrange(1, 6))])
    if numbers.random() < 0.7 and "%Y" not in wanted:
        wanted = "%Y " + wanted
    text = time.strftime(wanted, b) if 0 < seconds < 200_000_000_000 else ""
    if text and numbers.random() < 0.2:
        at = numbers.randrange(len(text))
        text = text[:at] + numbers.choice(["", "x", " ", "9", "0"]) + text[at + 1:]
    directives = [part for part in PARSED if part[0] == "%" and wanted.count(part) > 1]
    if ("%d" in wanted or "%D" in wanted) and "%Y" not in wanted or directives:
        continue
    if ("%F" in wanted and ("%Y" in wanted or "%m" in wanted or "%d" in wanted or "%D" in wanted)) or "%D" in wanted or "%T" in wanted:
        continue
    try:
        found = time.strptime(text, wanted)
        print(repr(text), repr(wanted), found, found.tm_zone, found.tm_gmtoff)
    except ValueError as error:
        print(repr(text), repr(wanted), error)
