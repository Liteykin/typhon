"""How many letters to change to get from one text to another, with a single row of the table."""


def distance(a: str, b: str) -> int:
    row = list(range(len(b) + 1))
    for i in range(len(a)):
        before = row[0]
        assert 0 <= before <= 1_000_000_000
        row[0] = i + 1
        for j in range(len(b)):
            cost = before if a[i] == b[j] else before + 1
            before, left = row[j + 1], row[j]
            assert 0 <= before <= 1_000_000_000 and 0 <= left <= 1_000_000_000
            row[j + 1] = min(cost, left + 1, before + 1)
    return row[-1]


first = "kitten sitting on a mat" * 100
second = "sitting kitten at the mall" * 100
print(distance(first, second))
