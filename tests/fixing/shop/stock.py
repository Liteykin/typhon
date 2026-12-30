class Item:
    def __init__(self, name: str, price: int):
        self.name = name
        self.price = price


class Stock:
    def __init__(self):
        self.items: list[Item] = []
        self.last: Item | None = None

    def put(self, name: str, price: int):
        self.last = Item(name, price)
        self.items.append(self.last)


def cheapest(stock: Stock):
    best = None
    for item in stock.items:
        if best is None or item.price < best.price:
            best = item
    print(best.price)
    return best
