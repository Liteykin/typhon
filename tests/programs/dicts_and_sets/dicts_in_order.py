"""Everything that an `OrderedDict` can do, and a cache made of one."""

from collections import OrderedDict

order: OrderedDict[str, int] = OrderedDict()
for index, name in enumerate(["pear", "apple", "fig", "kiwi"]):
    order[name] = index
print(order, len(order), order["fig"], "fig" in order, "plum" in order)
order.move_to_end("pear")
print(order)
order.move_to_end("kiwi", last=False)
order.move_to_end("pear")
order.move_to_end("kiwi", False)
print(order, list(order), list(reversed(order)))
print(order.popitem(), order.popitem(last=False), order)
order["apple"] = 50
order["plum"] = 7
order["lime"] = 8
print(order, order.get("plum"), order.get("none"), order.get("none", 3), order.pop("plum"), order.pop("plum", 0))
print(order.setdefault("new", 9), order.setdefault("new", 10), dict(order))
for name, number in order.items():
    print(name, number, end="; ")
print(list(order.keys()), list(order.values()))
del order["apple"]
print(order)
for key in ["nothing", "apple"]:
    try:
        del order[key]
    except KeyError as error:
        print("KeyError", error)
    try:
        order.move_to_end(key)
    except KeyError as error:
        print("KeyError", error)
a = OrderedDict([("a", 1), ("b", 2)])
b = OrderedDict([("b", 2), ("a", 1)])
c = OrderedDict({"a": 1, "b": 2})
print(a == b, a == c, a != b, dict(a) == dict(b), a | b, OrderedDict(x=1, y=2))
a |= OrderedDict([("c", 3)])
a.update([("d", 4), ("a", 0)])
a.update({"e": 5})
print(a, a.copy() == a, c)
c.clear()
print(c, bool(c), bool(a))
try:
    c.popitem()
except KeyError as error:
    print("KeyError", error)
c["again"] = 1
c["b"] = 2
print(c)


def change(how: int) -> None:
    items = OrderedDict([(1, "a"), (3, "b"), (5, "c")])
    seen: list[int] = []
    try:
        for key in items:
            seen.append(key)
            if len(seen) == 1:
                if how == 0:
                    items[1] = "z"
                elif how == 1:
                    items[8] = "z"
                elif how == 2:
                    items.pop(5)
                elif how == 3:
                    items.move_to_end(5)
                elif how == 4:
                    items.move_to_end(1)
                else:
                    items.clear()
            if how == 6 and len(seen) == 3:
                items[9] = "z"
    except RuntimeError as error:
        print("RuntimeError", error)
    print(how, seen, items)


for how in range(7):
    change(how)


class Cache:
    def __init__(self, size: int) -> None:
        self.size = size
        self.items: OrderedDict[int, str] = OrderedDict()

    def get(self, key: int) -> str:
        if key in self.items:
            self.items.move_to_end(key)
            return self.items[key]
        self.items[key] = str(key) * 2
        if len(self.items) > self.size:
            print("drops", self.items.popitem(last=False))
        return self.items[key]


cache = Cache(3)
for number in [1, 2, 3, 1, 4, 2, 1, 5]:
    print(cache.get(number), end=" ")
print(cache.items)
