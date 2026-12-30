class Item:
    def __init__(self, name, stock, price):
        self.name = name
        self.stock = stock
        self.price = price

    def in_stock(self):
        return self.stock > 0

    def label(self):
        return self.name


class Book(Item):
    def __init__(self, name, stock, price, author):
        super().__init__(name, stock, price)
        self.author = author

    def label(self):
        return f"{self.name} by {self.author}"


def load(lines):
    result = []
    for line in lines:
        parts = line.split(";")
        if len(parts) == 4:
            name = parts[0].split(":")[1]
            result.append(Book(name, int(parts[1]), float(parts[2]), parts[3]))
        else:
            name, stock, price = parts
            result.append(Item(name, int(stock), float(price)))
    return result
