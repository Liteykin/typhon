"""The difference between two texts, from a table of what they have in common."""


def lcs_table(a, b):
    table = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i in range(len(a) - 1, -1, -1):
        for j in range(len(b) - 1, -1, -1):
            if a[i] == b[j]:
                table[i][j] = table[i + 1][j + 1] + 1
            else:
                table[i][j] = max(table[i + 1][j], table[i][j + 1])
    return table


def diff(a, b):
    table = lcs_table(a, b)
    i = j = 0
    changes = []
    while i < len(a) and j < len(b):
        if a[i] == b[j]:
            changes.append((" ", a[i]))
            i, j = i + 1, j + 1
        elif table[i + 1][j] >= table[i][j + 1]:
            changes.append(("-", a[i]))
            i += 1
        else:
            changes.append(("+", b[j]))
            j += 1
    changes += [("-", line) for line in a[i:]]
    changes += [("+", line) for line in b[j:]]
    return changes


def hunks(changes, context=1):
    keep = set()
    for i, (kind, _) in enumerate(changes):
        if kind != " ":
            for j in range(max(0, i - context), min(len(changes), i + context + 1)):
                keep.add(j)
    group = []
    for i, change in enumerate(changes):
        if i in keep:
            group.append(change)
        elif group:
            yield group
            group = []
    if group:
        yield group


def distance(a, b):
    previous = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        current = [i]
        for j, y in enumerate(b, 1):
            current.append(min(previous[j] + 1, current[-1] + 1, previous[j - 1] + (x != y)))
        previous = current
    return previous[-1]


def similar(word, words, limit=2):
    found = [(distance(word, other), other) for other in words]
    return [other for d, other in sorted(found) if d <= limit]


old = "one two three four five six seven".split()
new = "one 2 three four six seven eight".split()
for group in hunks(diff(old, new)):
    print("@@")
    for kind, line in group:
        print(kind + line)
print(similar("appel", ["apple", "ape", "maple", "banana", "appeal"]), distance("", "abc"))
