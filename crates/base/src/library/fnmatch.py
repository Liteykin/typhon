# Names that fit a pattern as a shell has it. Such a pattern becomes a list of pieces: `*`, or
# something for one letter, which is `[` and all pairs of a first and a last letter that fit, or
# `!` and those that don't.
from os.path import normcase
from re import escape
from typing import Iterable

def fnmatch(name: str, pat: str) -> bool:
    return _fits(normcase(name), _pieces(normcase(pat)))

def fnmatchcase(name: str, pat: str) -> bool:
    return _fits(name, _pieces(pat))

def filter(names: Iterable[str], pat: str) -> list[str]:
    pieces = _pieces(normcase(pat))
    return [name for name in names if _fits(normcase(name), pieces)]

def filterfalse(names: Iterable[str], pat: str) -> list[str]:
    pieces = _pieces(normcase(pat))
    return [name for name in names if not _fits(normcase(name), pieces)]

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

# The parts of a regular expression for a pattern, and which of them stand for `*`.
def _translate(pat: str, star: str, question_mark: str) -> tuple[list[str], list[int]]:
    parts: list[str] = []
    stars: list[int] = []
    at = 0
    while at < len(pat):
        letter = pat[at]
        at += 1
        end = -1
        if letter == "[":
            end = pat.find("]", at + (2 if pat[at:at + 1] == "!" else 1))
        if letter == "*":
            stars.append(len(parts))
            parts.append(star)
            while pat[at:at + 1] == "*":
                at += 1
        elif letter == "?":
            parts.append(question_mark)
        elif end < 0:
            parts.append(escape(letter))
        else:
            parts.append(_translated_set(pat[at:end]))
            at = end + 1
    return parts, stars

def _translated_set(text: str) -> str:
    if "-" not in text:
        text = text.replace("\\", "\\\\")
    else:
        chunks: list[str] = []
        start = 0
        dash = text.find("-", 2 if text[0] == "!" else 1)
        while dash >= 0:
            chunks.append(text[start:dash])
            start = dash + 1
            dash = text.find("-", dash + 3)
        if start < len(text):
            chunks.append(text[start:])
        else:
            chunks[-1] += "-"
        for at in range(len(chunks) - 1, 0, -1):
            if chunks[at - 1][-1] > chunks[at][0]:
                chunks[at - 1] = chunks[at - 1][:-1] + chunks[at][1:]
                del chunks[at]
        text = "-".join([chunk.replace("\\", "\\\\").replace("-", "\\-") for chunk in chunks])
    if not text:
        return "(?!)"
    if text == "!":
        return "."
    for letter in "&~|":
        text = text.replace(letter, "\\" + letter)
    if text[0] == "!":
        text = "^" + text[1:]
    elif text[0] in "^[":
        text = "\\" + text
    return f"[{text}]"

# No group between two `*` has to be tried twice.
def translate(pat: str) -> str:
    parts, stars = _translate(pat, "*", ".")
    if not stars:
        return f"(?s:{''.join(parts)})\\z"
    text = "".join(parts[:stars[0]])
    for at, start in enumerate(stars[1:]):
        text += f"(?>.*?{''.join(parts[stars[at] + 1:start])})"
    return f"(?s:{text}.*{''.join(parts[stars[-1] + 1:])})\\z"
