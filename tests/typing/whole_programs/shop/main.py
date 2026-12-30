"""A small shop."""
import sys

from shop.items import Book, Item, load
from shop.orders import Order, cheapest
from shop import report


def parse(args):
    options = {"top": 3, "verbose": False}
    names = []
    for arg in args:
        if arg.startswith("--top="):
            options["top"] = int(arg[6:])
        elif arg == "-v":
            options["verbose"] = True
        else:
            names.append(arg)
    return names, options


def main():
    items = load(["apple;3;1.5", "pear;0;2.25", "book:Dune;2;9.99;Herbert"])
    order = Order("mark")
    for item in items:
        if item.in_stock():
            order.add(item, 2)
    print(order.total(), order.count)
    print(cheapest(order))
    report.show(order, width=30)
    found = order.find("pear")
    if found is None:
        print("no pear")


if __name__ == "__main__":
    main()
