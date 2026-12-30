"""`map`, `filter` and `sorted` with arguments that don't fit."""

from itertools import groupby

xs = [3, 1, 2]
print(list(map()))
print(list(map(str)))
print(list(filter(None)))
print(list(filter(None, xs, xs)))
print(list(map(str, *[xs])))
print(sorted(xs, key=lambda a, b: a))
print(sorted(xs, key=lambda: 1))
print(max(*xs, key=lambda x: -x))
print(min(xs, key=5))
print(list(map(lambda a, b: a + b, xs)))
print(list(map(lambda: 1, xs)))
print(list(map(str, xs, strict=True)))
print([key for key, _ in groupby(xs, key=lambda x, y: x)])
