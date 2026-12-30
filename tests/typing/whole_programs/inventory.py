"""A stock of data classes with tags, searched and printed."""

from dataclasses import dataclass, field


@dataclass
class Item:
    name: str
    price: float
    quantity: int = 0
    tags: list = field(default_factory=list)

    @property
    def value(self):
        return self.price * self.quantity


class Inventory:
    def __init__(self, items=None):
        self.items = items or []

    def add(self, name, price, quantity=1, *tags):
        item = Item(name, price, quantity, list(tags))
        self.items.append(item)
        return item

    def by_tag(self, tag):
        return [i for i in self.items if tag in i.tags]

    def total(self):
        return sum(i.value for i in self.items)

    def report(self):
        lines = ["%-10s %8s %4s" % ("name", "price", "qty")]
        for i in sorted(self.items, key=lambda i: i.name):
            lines.append("%-10s %8.2f %4d" % (i.name, i.price, i.quantity))
        return "\n".join(lines)


inv = Inventory()
inv.add("hammer", 12.5, 3, "tool", "steel")
inv.add("nail", 0.05, 1000, "steel")
inv.add("glue", 3.2)
print(inv.report())
print([i.name for i in inv.by_tag("steel")], round(inv.total(), 2))
