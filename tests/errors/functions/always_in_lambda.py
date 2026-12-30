"""Shifts and divisions in lambdas and generators that fail for every item."""

xs = [1, 2]
if xs[0] == 1:
    a, b = map(lambda a: a << -1, xs)
if xs[0] == 1:
    a, b = (c << -1 for c in xs)
if xs[0] == 1:
    for y in map(lambda a: a // 0, xs):
        print(y)
print(sorted(xs, key=lambda a: a << -1))
