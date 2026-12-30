"""Wrong keys and values for `Counter`, `defaultdict` and `OrderedDict`."""

from collections import Counter, OrderedDict, defaultdict


class Named:
    def __init__(self, name: str) -> None:
        self.name = name


def total(counts: dict[str, int]) -> int:
    return sum(counts.values())


counts = Counter("aab")
print(total(counts))
print(isinstance(counts, dict), isinstance(counts, (int, dict)))
print(counts == {"a": 2, "b": 1}, {"x": 1} | counts, {**counts})
counts["a"] = "b"
print(counts[1], counts.most_common("a"), counts + 1)
print(Counter([[1]]))
print(Counter([Named("a")]))
empty = Counter()
by_length = defaultdict(0)
groups: defaultdict[str, list[int]] = defaultdict(list)
groups["a"].append("b")
groups[0].append(1)
order: OrderedDict[str, int] = OrderedDict()
order.move_to_end(1)
print(order < order)
