"""A text that grows in a loop, while others can be the same text."""


def as_second(empty: str, count: int) -> list[str]:
    # An empty text plus another one is that other one, which goes on growing here.
    kept: list[str] = []
    text = "start"
    for i in range(count):
        text += "ab"
        if i % 5 == 4:
            same = empty + text
            kept.append(same)
    return kept


def stored(words: list[str]) -> list[str]:
    kept: list[str] = []
    text = ""
    for word in words:
        text += word
        if len(text) % 2 == 0:
            kept.append(text)
    kept.append(text)
    return kept


def from_outside(text: str, count: int) -> tuple[str, str]:
    before = text
    for i in range(count):
        text += chr(97 + i % 26)
    return before, text


def twice(count: int) -> tuple[str, str]:
    a = b = "é"
    for i in range(count):
        a += "x"
        b += a[-1] + "ü"
    return a, b


words = ["one", "two", "", "three"] * 3
print(as_second("", 40))
print(stored(words))
print(from_outside("abc" * 2, 30), from_outside("", 3))
print(twice(12))
