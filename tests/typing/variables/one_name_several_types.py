"""Untyped: one name for several things."""


def words(source):
    source = source.split("\n")
    result = []
    for line in source:
        line = line.split()
        result.append(line)
    return result


def total(items):
    items = [int(item) for item in items]
    value = sum(items)
    value = "sum " + str(value)
    return value


def swap(pairs):
    pairs = dict(pairs)
    return pairs["a"]


print(words("a b\nc"), total(["1", "2"]), swap([("a", 1)]))
