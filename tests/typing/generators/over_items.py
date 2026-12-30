"""Functions that only go over their parameter take any `Iterable`."""


def count(items):
    n = 0
    for _ in items:
        n += 1
    return n


def longest(words):
    best = ""
    for word in words:
        if len(word) > len(best):
            best = word
    return best


def first(items):
    for item in items:
        return item
    return None


def mean(values):
    total = 0.0
    n = 0
    for value in values:
        total += value
        n += 1
    return total / n if n else 0.0


def evens(limit):
    for i in range(limit):
        if i % 2 == 0:
            yield i


class Numbers:
    def __init__(self, upto):
        self.upto = upto

    def __iter__(self):
        for i in range(self.upto):
            yield i * 1.5


words = ["a", "bbb", "cc"]
print(count(w for w in words if len(w) > 1), count(words), count(evens(9)))
print(longest(w * 2 for w in words), longest(words))
print(first(evens(4)), mean(Numbers(4)), mean(x * 0.5 for x in range(4)), mean([1.5, 2.5]))
