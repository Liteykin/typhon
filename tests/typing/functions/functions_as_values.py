"""Parameters that are functions, given as names, classes, methods and lambdas."""

from functools import reduce


def double(x):
    return x * 2


def show(x):
    return f"<{x}>"


def every(function, items):
    return [function(item) for item in items]


def convert(text, kind):
    return kind(text)


def longer(best, word):
    return word if len(word) > len(best) else best


def add_up(total, item):
    return total + item[1]


print(every(double, [1, 2]), every(show, [1, 2]), every(str, [3]), every(lambda x: x > 1, [1, 2]))
print(convert("12", int) + 1, convert("1.5", float), convert("ab", len), convert("a", str.upper))
print(reduce(longer, ["a", "bcd", "ef"], ""), reduce(add_up, [("a", 1), ("b", 2)], 0))
