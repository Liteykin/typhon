"""Characters by their places in texts where they take one to four bytes."""

import sys

ONE = len(sys.argv)
ALPHABET = "aé€😀b"


def text_of(length: int, step: int) -> str:
    return "".join([ALPHABET[i * step % 7 % 5] if i % 11 < 6 else "x" for i in range(length)])


def onwards(text: str) -> list[str]:
    found: list[str] = []
    at = 0
    while at < len(text):
        found.append(text[at])
        at += 1
    return found


def back(text: str) -> list[str]:
    return [text[-i - 1] for i in range(len(text))]


def jumping(text: str) -> str:
    places = [i * 37 % len(text) for i in range(len(text))]
    return "".join([text[place] + text[place : place + 9] + text[max(place - 20, 0) : place] for place in places])


def cut(text: str) -> list[str]:
    parts: list[str] = []
    start = at = 0
    while at < len(text):
        char = text[at]
        at += 1
        if char == "€":
            parts.append(text[start : at - 1])
            start = at
    parts.append(text[start:])
    return parts


def grown(piece: str) -> str:
    """Looks at a text after each step in which it grows."""
    text, seen = "é", ""
    for _ in range(40 * ONE):
        text += piece
        seen += text[len(text) - 1] + text[len(text) // 2]
    return seen


def one_after_the_other() -> str:
    """Each of these can be where the one before was, and has its character somewhere else."""
    seen = ""
    for i in range(40 * ONE):
        text = "x" * (i % 5) + "é" + "abcde"[i % 5 :] + "z" * ONE
        seen += text[4] + text[len(text) - 1] + text[i % 5]
    return seen


for length in (1, 2, 7, 8, 9, 16, 17, 40, 300):
    for step in (1, 2, 3):
        text = text_of(length * ONE, step)
        letters = list(text)
        assert onwards(text) == letters, text
        assert back(text) == letters[::-1], text
        wanted = [letters[i * 37 % length] + "".join(letters[i * 37 % length :][:9]) for i in range(length)]
        assert jumping(text).startswith(wanted[0]), text
        assert "€".join(cut(text)) == text, text
        for start in range(0, length, 5):
            for stop in range(start, length + 1, 3):
                assert text[start:stop] == "".join(letters[start:stop]), (text, start, stop)
        assert [ord(char) for char in text] == [ord(text[i]) for i in range(length)], text
print(jumping(text_of(30, 2)), text_of(40, 3)[::-3], cut(text_of(60, 1)))
a, b = text_of(50, 1), text_of(50, 2)
print("".join([a[i] + b[i] + a[i - 1] + b[-i] for i in range(50)]))
print(grown("ab"), grown("a€"), one_after_the_other())
long = "é" + "abcdefghijk" * 60 * ONE + "€€" + "lmnop" * 90 * ONE
assert onwards(long) == list(long)
assert back(long) == list(long)[::-1]
assert [long[i * 97 % len(long)] for i in range(500)] == [list(long)[i * 97 % len(long)] for i in range(500)]
