"""Splits a text into words and joins them again."""


def longest(text: str) -> int:
    best = 0
    for word in text.split():
        if len(word) > best:
            best = len(word)
    return best


text = "the quick brown fox jumps over the lazy dog, " * 50_000
total = 0
for _ in range(10):
    total += longest(text) + len("-".join(text.split(" ")))
print(total)
