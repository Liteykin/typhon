"""`index`, `count`, `in` and `remove` for lists of every kind of item and of many lengths."""


def every(n: int) -> None:
    ints = [i * 3 - 40 for i in range(n)]
    bools = [i == n - 1 for i in range(n)]
    floats = [i / 2 for i in range(n)]
    words = [str(i) for i in range(n)]
    pairs = [(i, str(i)) for i in range(n)]
    some: list[int | None] = [i if i % 2 == 1 else None for i in range(n)]
    lists = [[i] for i in range(n)]
    for i in range(n):
        a = ints.index(ints[i])
        b = floats.index(floats[i])
        c = words.index(words[i])
        d = pairs.index(pairs[i])
        e = some.index(some[i])
        f = lists.index([i])
        if not a == b == c == d == f == i or e != (i if i % 2 == 1 else 0):
            print("wrong", i, a, b, c, d, e, f)
    print(n, bools.index(True), ints.count(5), 5 in ints, 6 in ints)
    while len(ints) > 2:
        ints.remove(ints[len(ints) // 2])
        floats.remove(floats[len(floats) // 3])
        words.remove(words[-1])
        pairs.remove(pairs[1])
        lists.remove(lists[len(lists) - 1])
    print(ints, floats, words, pairs, lists)


for n in [1, 2, 3, 7, 31, 32, 33, 64, 100]:
    every(n)
print([1, 2, 3].index(3), [True, False].index(False), [5, 6, 5].index(5))
v = [1, 2, 3, 2]
v.remove(2)
print(v)
