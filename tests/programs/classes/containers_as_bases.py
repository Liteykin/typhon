"""Classes based on containers of `collections`."""

from collections import Counter, OrderedDict, deque


class Letters(Counter[str]): ...


class Prices(OrderedDict[str, int]): ...


class Waiting(deque[int]): ...


letters = Letters("banana")
print(letters["a"], letters["x"], letters.most_common(1))
prices = Prices()
prices["tea"] = 3
prices["bread"] = 2
prices.move_to_end("tea")
print(prices, list(prices))
waiting = Waiting([1, 2])
waiting.append(3)
waiting.rotate(1)
print(list(waiting), len(waiting))
