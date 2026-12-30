"""Builds a text in capitals, letter by letter."""


def shout(text: str) -> str:
    out = ""
    for c in text:
        if "a" <= c <= "z":
            out += chr(ord(c) - 32)
        else:
            out += c
    return out


text = "the quick brown fox jumps over the lazy dog, " * 100_000
total = 0
for _ in range(5):
    total += shout(text).count("O")
print(total)
