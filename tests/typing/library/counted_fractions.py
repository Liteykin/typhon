"""A `Counter` that adds up floats."""

from collections import Counter, defaultdict

prices = Counter()
prices["a"] += 1.5
prices["b"] += 2
print(prices["a"], prices["b"])


def weigh(rows):
    total = Counter()
    for name, weight in rows:
        total[name] += weight
    return total


found = weigh([("a", 0.5), ("b", 1.5), ("a", 2.0)])
print(sorted(found.items()), found.most_common(1))
