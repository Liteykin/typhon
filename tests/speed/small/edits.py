"""How many letters to change to get from one text to another, with a table of lists."""


def distance(a: str, b: str) -> int:
    table = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i in range(len(a) + 1):
        table[i][0] = i
    for j in range(len(b) + 1):
        table[0][j] = j
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            cost = 0 if a[i - 1] == b[j - 1] else 1
            table[i][j] = min(table[i - 1][j] + 1, table[i][j - 1] + 1, table[i - 1][j - 1] + cost)
    return table[len(a)][len(b)]


first = "the quick brown fox jumps over the lazy dog " * 20
second = "a slow green turtle crawls under the busy cat " * 20
print(sum(distance(first[i:], second) for i in range(12)))
