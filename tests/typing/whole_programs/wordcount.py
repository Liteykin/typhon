"""Counts words with a generator, and prints them as a histogram."""

import sys

STOP = {"the", "a", "of", "and"}
TEXT = """The quick brown fox jumps over the lazy dog.
The dog sleeps; the fox laughs, and laughs!
A story of a dog and a fox."""


def words(text):
    current = ""
    for c in text.lower():
        if c.isalpha():
            current += c
        elif current:
            yield current
            current = ""
    if current:
        yield current


def count(items):
    counts = {}
    for item in items:
        counts[item] = counts.get(item, 0) + 1
    return counts


def top(counts, n=3):
    return sorted(counts.items(), key=lambda pair: (-pair[1], pair[0]))[:n]


def histogram(counts, width=20):
    most = max(counts.values())
    for word, n in top(counts, 5):
        bar = "#" * (n * width // most)
        print(f"{word:>8} {bar} {n}")


def longest(items):
    best = ""
    for item in items:
        if len(item) > len(best):
            best = item
    return best


def by_length(items):
    groups = {}
    for item in items:
        groups.setdefault(len(item), set()).add(item)
    return groups


def main(args):
    text = " ".join(args) if args else TEXT
    counts = count(w for w in words(text) if w not in STOP)
    print(top(counts))
    histogram(counts)
    print(longest(counts))
    for size, group in sorted(by_length(counts).items()):
        print(size, sorted(group))
    letters = count(c for c in text if c.isalpha())
    print(top(letters, 4))
    print(sum(counts.values()) / len(counts))


if __name__ == "__main__":
    main(sys.argv[1:])
