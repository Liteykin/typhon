"""Counts the vowels of a text with `in`."""


def vowels(text: str) -> int:
    count = 0
    for c in text:
        if c in "aeiou":
            count += 1
    return count


text = "the quick brown fox jumps over the lazy dog, " * 100_000
print(sum(vowels(text) for _ in range(20)))
