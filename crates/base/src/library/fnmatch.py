# Later: translate
# Names that fit a pattern as a shell has it. Such a pattern becomes a list of pieces: `*`, or
# something for one letter, which is `[` and all pairs of a first and a last letter that fit, or
# `!` and those that don't.
from typing import Iterable

def fnmatch(name: str, pat: str) -> bool:
    return _fits(name, _pieces(pat))

def fnmatchcase(name: str, pat: str) -> bool:
    return _fits(name, _pieces(pat))

def filter(names: Iterable[str], pat: str) -> list[str]:
    pieces = _pieces(pat)
    return [name for name in names if _fits(name, pieces)]

def filterfalse(names: Iterable[str], pat: str) -> list[str]:
    pieces = _pieces(pat)
    return [name for name in names if not _fits(name, pieces)]

def _pieces(pattern: str) -> list[str]:
    pieces: list[str] = []
    at = 0
    while at < len(pattern):
        letter = pattern[at]
        at += 1
        end = -1
        if letter == "[":
            end = pattern.find("]", at + (2 if pattern[at:at + 1] == "!" else 1))
        if letter == "*":
            if not pieces or pieces[-1] != "*":
                pieces.append("*")
        elif letter == "?":
            pieces.append("!")
        elif end < 0:
            pieces.append("[" + letter + letter)
        else:
            pieces.append(_pairs(pattern[at:end]))
            at = end + 1
    return pieces

# What stands between brackets.
def _pairs(text: str) -> str:
    parts: list[str] = []
    start = 0
    dash = text.find("-", 2 if text[0] == "!" else 1)
    while dash >= 0:
        parts.append(text[start:dash])
        start = dash + 1
        dash = text.find("-", dash + 3)
    if start < len(text):
        parts.append(text[start:])
    else:
        parts[-1] += "-"
    # Between two parts is a range. Without any letter in it, it isn't there.
    for at in range(len(parts) - 1, 0, -1):
        if parts[at - 1][-1] > parts[at][0]:
            parts[at - 1] = parts[at - 1][:-1] + parts[at][1:]
            del parts[at]
    pairs = "["
    if parts[0].startswith("!"):
        pairs = "!"
        parts[0] = parts[0][1:]
    last = len(parts) - 1
    for at, part in enumerate(parts):
        if at > 0:
            pairs += parts[at - 1][-1] + part[0]
        for letter in part[at > 0:len(part) - (at < last)]:
            pairs += letter + letter
    return pairs

def _fits(name: str, pieces: list[str]) -> bool:
    at = 0
    place = 0
    star = -1
    after = 0
    while at < len(name):
        piece = pieces[place] if place < len(pieces) else ""
        if piece == "*":
            star = place
            after = at
            place += 1
        elif piece and _has(piece, name[at]):
            at += 1
            place += 1
        elif star >= 0:
            # The last `*` takes one more letter.
            after += 1
            at = after
            place = star + 1
        else:
            return False
    return place == len(pieces) or pieces[place:] == ["*"]

def _has(piece: str, letter: str) -> bool:
    for at in range(1, len(piece), 2):
        if piece[at] <= letter <= piece[at + 1]:
            return piece[0] == "["
    return piece[0] == "!"
