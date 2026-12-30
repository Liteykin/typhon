"""Wrong methods, items and indexes, and empty lists that nothing gives a type."""


def total(xs: list[float], ys: list) -> float:
    xs.apend(1.0)
    xs.append(1)
    xs[1.5] = 2.0
    for x in 5:
        print(x)
    print(xs == 3, 1 in 2, xs + 1, len(5), sum(xs), sum([[1]]))
    return xs[0]


empty = []
numbers = []
numbers.append(2.5)
mixed = [1, 2.5]
print(total([1, 2], [1]), total([1.0, 2.5]), xs[0])
