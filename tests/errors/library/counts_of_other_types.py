"""The counts of a dictionary have to be of the types that the `Counter` has."""

from collections import Counter, defaultdict
from typing import Any


class Stock(Counter[str]):
    pass


flags: dict[str, bool] = {"a": True}
rates: defaultdict[str, float] = defaultdict(float)
numbers: defaultdict[int, int] = defaultdict(int)
row: dict[str, Any] = {"a": 3}
anything: Any = {"a": 3}

total: Counter[str] = Counter()
total.update(flags)
total.update(rates)
total.update(numbers)
total.subtract(row)
total.subtract(anything)
print(total, Counter(rates))

stock = Stock(rates)
stock.update(row)
stock.subtract(rates)
print(stock)
