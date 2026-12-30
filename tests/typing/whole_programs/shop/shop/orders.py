class Order:
    def __init__(self, customer):
        self.customer = customer
        self.lines = {}
        self.items = []
        self.discount = None

    def add(self, item, count):
        self.lines[item.name] = self.lines.get(item.name, 0) + count
        self.items.append(item)

    def total(self):
        amount = 0.0
        for item in self.items:
            amount += item.price * self.lines[item.name]
        if self.discount is not None:
            amount -= self.discount
        return amount

    def give(self, discount):
        self.discount = discount

    def find(self, name):
        for item in self.items:
            if item.name == name:
                return item
        return None

    @property
    def count(self):
        return sum(self.lines.values())


def cheapest(order):
    best = None
    for item in order.items:
        if best is None or item.price < best.price:
            best = item
    return best.label() if best else "nothing"
