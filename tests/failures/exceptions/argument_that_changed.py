"""The text of an uncaught exception shows what its arguments look like at the end."""


class Order:
    def __init__(self, number: int) -> None:
        self.number = number
        self.items: list[str] = []

    def add(self, item: str) -> None:
        self.items.append(item)
        if len(self.items) > 2:
            raise ValueError(self)

    def __repr__(self) -> str:
        return f"Order({self.number}, {self.items})"


order = Order(7)
try:
    for item in ["a", "b", "c", "d"]:
        order.add(item)
except ValueError as error:
    order.items.append("last")
    raise KeyError(order.items, 1) from error
