"""Groups of a match whose number is only known when the program runs."""

import re


def group(match: re.Match[str], number: int) -> str | None:
    return match[number]


match = re.match("(a)(b)?", "a")
assert match
for number in range(3):
    print(group(match, number), match.group(number))
print(match.group(0, 2))
