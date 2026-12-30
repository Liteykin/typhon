"""What `keys`, `values` and `items` return sees every later change of the dictionary."""

import sys

prices = {"tea": 2.5, "milk": 1.0}
keys = prices.keys()
values = prices.values()
items = prices.items()
print(keys, values, items, len(keys), len(values), len(items))
prices["cake"] = 3.0 * len(sys.argv)
print(keys, values, items, len(keys))
print("cake" in keys, 1.0 in values, ("tea", 2.5) in items, ("tea", 3.0) in items, ("no", 1.0) in items)
print(list(reversed(keys)), list(reversed(values)), list(reversed(items)))
print(sorted(keys), sum(values), max(items), [key.upper() for key in keys])
print(keys & {"tea", "x"}, sorted(keys | {"x"}), sorted(keys - {"tea"}), sorted(keys ^ {"tea", "x"}))
other = {"tea": 1.0, "rum": 9.0}
print(keys & other.keys(), sorted(keys - other.keys()), keys.isdisjoint(other), keys == other.keys())
print(keys == {"tea", "milk", "cake"}, items == prices.copy().items(), type(keys).__name__)


class Shop:
    def __init__(self, prices: dict[str, float]) -> None:
        self.names = prices.keys()

    def has(self, name: str) -> bool:
        return name in self.names


shop = Shop(prices)
print(shop.has("tea"), shop.has("rum"))
for name, price in items:
    print(name, price)
empty: dict[int, str] = {}
print(empty.keys(), empty.values(), empty.items(), not empty.keys())
