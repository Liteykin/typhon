"""How many letters to change to get from one text to another, with a table of lists."""


def distance(a: str, b: str) -> int:
    table = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i in range(len(a) + 1):
        row = table[i]
        assert row
        row[0] = i
    first = table[0]
    assert len(first) == len(b) + 1
    for j in range(len(b) + 1):
        first[j] = j
    for i in range(1, len(a) + 1):
        above, row = table[i - 1], table[i]
        assert len(above) == len(b) + 1 and len(row) == len(b) + 1
        for j in range(1, len(b) + 1):
            cost = 0 if a[i - 1] == b[j - 1] else 1
            up, left, before = above[j], row[j - 1], above[j - 1]
            assert up <= 1_000_000_000 and left <= 1_000_000_000 and before <= 1_000_000_000
            row[j] = min(up + 1, left + 1, before + cost)
    last = table[-1]
    assert last
    return last[-1]


first = "the quick brown fox jumps over the lazy dog " * 20
second = "a slow green turtle crawls under the busy cat " * 20
total = 0
for i in range(12):
    letters = distance(first[i:], second)
    assert 0 <= letters <= 1_000_000_000
    total += letters
print(total)
