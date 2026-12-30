"""Attributes without a type, which get it from what `__init__` gives them."""


class Everything:
    def __init__(self, n: int, x: float, name: str, items: list[int]) -> None:
        self.negative = -n
        self.half = -x
        self.sum = n + 1
        self.part = n / 2
        self.mixed = n * x
        self.power = n**2
        self.text = name + "!"
        self.line = "-" * n
        self.other_line = n * "="
        self.many = items * 2
        self.more = 2 * items
        self.hex = hex(n)
        self.flag = bool(n)
        self.kept = sorted(items)
        self.pair = (n, name)
        self.fixed = tuple(items)
        self.set = {1, 2}
        self.dict = {"a": 1.5}
        self.nested = [[1], [2]]
        self.test = n > 1
        self.both = n > 1 and x > 1
        self.choice = 1 if n > 1 else 2
        self.not_it = not n
        self.length = len(items)
        self.all = [n for n in items]
        self.count = max(items)
        self.shown = f"{n}"


e = Everything(3, 2.5, "a", [3, 1])
print(e.negative, e.half, e.sum, e.part, e.mixed, e.power, e.text, e.line, e.other_line, e.many, e.more, e.hex)
print(e.flag, e.kept, e.pair, e.fixed, e.set, e.dict, e.nested, e.test, e.both, e.choice, e.not_it, e.length)
print(e.all, e.count, e.shown)
