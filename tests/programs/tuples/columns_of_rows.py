"""`zip(*rows)` turns rows into columns."""

rows = [[1, 2, 3], [4, 5, 6]]
for column in zip(*rows):
    print(column, sum(column))
print(list(zip(*rows)), [list(c) for c in zip(*rows)], list(map(list, zip(*rows))))
print(list(zip(*[[1, 2], [3]])), list(zip(*[(1, 2), (3, 4)])), list(zip(*["abc", "de"])))
pairs = [("a", 1), ("b", 2), ("c", 3)]
names, numbers = zip(*pairs)
print(names, numbers, max(numbers))
letters, counts = map(list, zip(*pairs))
letters.append("z")
print(letters, counts)
one, two, three = zip(*[(1, "x", 2.5), (2, "y", 3.5)])
print(one, two, three)
a, b, c = zip(*rows)
print(a, b, c)
first, *rest = zip(*rows)
print(first, rest)
empty: list[tuple[str, int]] = []
try:
    x, y = zip(*empty)
except ValueError as e:
    print(e)
try:
    p, q = zip(*rows)
except ValueError as e:
    print(e)
try:
    p, q, r, s = zip(*rows)
except ValueError as e:
    print(e)
print(list(zip(*[r for r in rows if r[0] > 100])))
words = ["one", "two"]
print(["".join(t) for t in zip(*words)])
turned = [list(r)[::-1] for r in zip(*rows)]
print(turned, tuple(zip(*rows)), len(list(zip(*rows))), sorted(zip(*rows), reverse=True))
print([max(c) - min(c) for c in zip(*rows)], any(sum(c) == 9 for c in zip(*rows)))
grid = [[1, 2], [3, 4]]
for column in zip(*grid):
    grid[1].append(9)
    grid[0].append(8)
    print(column)
    if len(column) > 1 and len(grid[0]) > 5:
        break
m = {"x": [1, 2], "y": [3, 4]}
for values in zip(*m.values()):
    print(dict(zip(m, values)))
left, right = map(list, zip(*[[1, 2], [3, 4]]))
left.append(5)
print(left, right)


def zipped(zip: list[int]) -> int:
    return len(zip)


print(zipped([1, 2]))
points = [(1.0, 2.0), (3.0, 4.0)]
xs, ys = zip(*points)
print(sum(xs), sum(ys), min(xs), max(ys))
for i, both in enumerate(zip(*points)):
    print(i, both)
print(list(zip(*(r for r in rows))))
sized: list[tuple[int, ...]] = [(1, 2, 3), (4, 5), (6, 7, 8, 9)]
first_of, last_of = zip(*sized)
print(list(zip(*sized)), first_of, last_of, list(map(list, zip(*sized))), list(zip(*sized[:0])))
firsts, lasts = map(list, zip(*sized))
letters, others = zip(*["ab", "cde"])
print(firsts, lasts, letters, others)
more, rest = map(list, zip(*["ab", "cde"]))
print(more, rest, list(zip(*["", "x"])), list(zip(*words[:0])))
for column in zip(*[(1, 2, 3), (4, 5, 6)]):
    print(column, end=" ")
for column in zip(*[(1, 2, 3, 4), (5, 6, 7, 8)]):
    print(column, end=" ")
triples: list[tuple[int, int, int]] = []
fours: list[tuple[str, int, float, bool]] = [("a", 1, 1.5, True), ("b", 2, 2.5, False)]
print(list(zip(*triples)), list(zip(*[(1, 2, 3, 4)][:0])))
w, x4, y4, z4 = zip(*fours)
print(w, x4, y4, z4)
one_of, two_of, three_of = map(list, zip(*[(1, "x", 2.5), (2, "y", 3.5)]))
one_of.append(3)
print(one_of, two_of, three_of)
for sort in ("three", "four", "lists", "three lists"):
    try:
        if sort == "three":
            g, h, i3 = zip(*triples)
        elif sort == "four":
            j, k, l4, m4 = zip(*fours[:0])
        elif sort == "lists":
            o, q4 = map(list, zip(*empty))
        else:
            r3, s3, t3 = map(list, zip(*triples))
        print("never")
    except ValueError as e:
        print(sort, e)
