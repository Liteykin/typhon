"""A stock that is read from lines of text, with tags and prices."""

import sys


class Item:
    def __init__(self, name, price, count=1, tags=()):
        self.name = name
        self.price = price
        self.count = count
        self.tags = list(tags)

    def value(self):
        return self.price * self.count

    def __str__(self):
        return f"{self.name} x{self.count} @ {self.price:.2f}"

    def __lt__(self, other):
        return self.name < other.name


class Inventory:
    def __init__(self):
        self.items = {}
        self.by_tag = {}

    def add(self, item):
        if item.name in self.items:
            self.items[item.name].count += item.count
        else:
            self.items[item.name] = item
        for tag in item.tags:
            self.by_tag.setdefault(tag, []).append(item)

    def remove(self, name, count=1):
        item = self.items[name]
        if item.count < count:
            raise ValueError(f"only {item.count} of {name}")
        item.count -= count
        if item.count == 0:
            del self.items[name]
        return item

    def total(self):
        return sum(i.value() for i in self.items.values())

    def search(self, predicate):
        return sorted(i for i in self.items.values() if predicate(i))


def parse_line(line):
    parts = line.split(";")
    name, price, count = parts[:3]
    tags = parts[3].split(",") if len(parts) > 3 else []
    return Item(name.strip(), float(price), int(count), tags)


DATA = """
hammer; 12.50; 3; tool,steel
nail;0.02;1000;steel
glue;3.99;12
hammer;12.50;2
"""


def load(text):
    inventory = Inventory()
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if not line:
            continue
        try:
            inventory.add(parse_line(line))
        except ValueError as e:
            errors.append((number, str(e)))
    return inventory, errors


def show(items, out=sys.stdout):
    for item in items:
        print(item, file=out)


inventory, errors = load(DATA + "broken;x;1\n")
show(inventory.search(lambda i: i.price > 1))
print(f"{inventory.total():.2f}", errors)
print({tag: [i.name for i in items] for tag, items in inventory.by_tag.items()})
try:
    inventory.remove("glue", 20)
except ValueError as e:
    print("error:", e)
inventory.remove("glue", 12)
print(sorted(inventory.items))
