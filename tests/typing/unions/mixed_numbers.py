"""Whole numbers and floats in the same lists, tuples and variables."""

values = [1, 2.5, 3]
print(sum(values), max(values))
prices = {"a": 1, "b": 2.5}
print(prices["b"] * 2)


def mean(xs):
    return sum(xs) / len(xs)


def scale(xs, by):
    return [x * by for x in xs]


print(mean([1, 2, 3.5]), mean([1, 2]))
print(scale([1, 2.0], 0.5))
rows = [(1, 0.5), (2, 1)]
for n, weight in rows:
    print(n * weight)
total = 0
for value in values:
    total += value
print(total)
points = []
points.append((0, 0))
points.append((1.5, 2))
print(len(points))
