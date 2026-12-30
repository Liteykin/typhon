"""A shop: takes orders, works out discounts, taxes and postage, keeps the stock, and reports what was sold."""

from abc import ABC, abstractmethod
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from enum import Enum


class Category(Enum):
    BOOKS = "books"
    GAMES = "games"
    GARDEN = "garden"
    KITCHEN = "kitchen"


class Tier(Enum):
    BASIC = 0
    SILVER = 3
    GOLD = 7


@dataclass(frozen=True)
class Customer:
    number: int
    name: str
    country: str
    tier: Tier


@dataclass(frozen=True)
class Product:
    code: str
    title: str
    category: Category
    price: int
    weight: int


@dataclass
class Item:
    product: Product
    quantity: int

    @property
    def price(self) -> int:
        return self.product.price * self.quantity


@dataclass
class Order:
    customer: Customer
    month: int
    items: list[Item] = field(default_factory=list)

    @property
    def price(self) -> int:
        return sum([item.price for item in self.items])


class OutOfStock(Exception):
    def __init__(self, product: Product) -> None:
        super().__init__(f"there isn't enough of {product.title}")
        self.product = product


class Discount(ABC):
    name = ""

    @abstractmethod
    def amount(self, order: Order) -> int:
        """How many cents an order gets cheaper."""


class LoyaltyDiscount(Discount):
    name = "loyalty"

    def amount(self, order: Order) -> int:
        return order.price * order.customer.tier.value // 100


class BulkDiscount(Discount):
    name = "bulk"

    def __init__(self, quantity: int, percent: int) -> None:
        self.quantity = quantity
        self.percent = percent

    def amount(self, order: Order) -> int:
        return sum([item.price * self.percent // 100 for item in order.items if item.quantity >= self.quantity])


class SeasonDiscount(Discount):
    name = "season"

    def __init__(self, category: Category, months: set[int], percent: int) -> None:
        self.category = category
        self.months = months
        self.percent = percent

    def amount(self, order: Order) -> int:
        if order.month not in self.months:
            return 0
        return sum([item.price * self.percent // 100 for item in order.items if item.product.category is self.category])


@dataclass(frozen=True)
class Invoice:
    order: Order
    discounts: dict[str, int]
    tax: int
    postage: int

    @property
    def net(self) -> int:
        return self.order.price - sum(self.discounts.values())

    @property
    def total(self) -> int:
        return self.net + self.tax + self.postage


TAXES = {"AT": 20, "DE": 19, "FR": 20, "JP": 10, "SE": 25}


class Shop:
    def __init__(self, products: list[Product], discounts: list[Discount]) -> None:
        self.discounts = discounts
        self.stock = {product.code: 400 for product in products}
        self.invoices: list[Invoice] = []
        self.refused: Counter[str] = Counter()

    def reserve(self, order: Order) -> None:
        """Takes all items of an order out of the stock, or none of them."""
        needed: Counter[str] = Counter()
        for item in order.items:
            needed[item.product.code] += item.quantity
            if needed[item.product.code] > self.stock[item.product.code]:
                raise OutOfStock(item.product)
        for code, quantity in needed.items():
            self.stock[code] -= quantity

    def accept(self, order: Order) -> None:
        try:
            self.reserve(order)
        except OutOfStock as problem:
            self.refused[problem.product.code] += 1
            self.stock[problem.product.code] += 250
            return
        discounts = {discount.name: amount for discount in self.discounts if (amount := discount.amount(order)) > 0}
        net = order.price - sum(discounts.values())
        weight = sum([item.product.weight * item.quantity for item in order.items])
        postage = 0 if net >= 10_000 else 490 + 100 * (weight // 1000)
        self.invoices.append(Invoice(order, discounts, net * TAXES[order.customer.country] // 100, postage))


def money(cents: int) -> str:
    return f"{cents // 100:,}.{cents % 100:02}"


def report(shop: Shop) -> None:
    sales: defaultdict[Category, list[int]] = defaultdict(lambda: [0] * 4)
    spent: defaultdict[Customer, int] = defaultdict(int)
    given: Counter[str] = Counter()
    sold: Counter[Product] = Counter()
    for invoice in shop.invoices:
        order = invoice.order
        spent[order.customer] += invoice.total
        given.update(invoice.discounts)
        for item in order.items:
            sales[item.product.category][(order.month - 1) // 3] += item.price
            sold[item.product] += item.quantity

    print(f"{'sales':<10}" + "".join([f"{f'quarter {i}':>16}" for i in range(1, 5)]) + f"{'year':>18}")
    for category, quarters in sorted(sales.items(), key=lambda entry: -sum(entry[1])):
        print(f"{category.value:<10}" + "".join([f"{money(x):>16}" for x in quarters]) + f"{money(sum(quarters)):>18}")
    print("\nbest customers")
    for customer, cents in sorted(spent.items(), key=lambda entry: (-entry[1], entry[0].name))[:5]:
        print(f"{customer.name:<14} {customer.country} {customer.tier.name.lower():<7}{money(cents):>14}")
    print("\nbest products")
    for product, count in sorted(sold.items(), key=lambda entry: (-entry[1], entry[0].code))[:5]:
        print(f"{product.code} {product.title:<16}{count:>7}{shop.refused[product.code]:>5} times out of stock")
    print()
    for name, cents in sorted(given.items()):
        print(f"{name:<10}{money(cents):>16}")
    total = sum([invoice.total for invoice in shop.invoices])
    print(f"{len(shop.invoices):,} invoices over {money(total)}, {sum(shop.refused.values()):,} orders refused")


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def below(self, limit: int) -> int:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return (self.state >> 8) % limit


TITLES = {
    Category.BOOKS: ["atlas", "novel"],
    Category.GAMES: ["puzzle", "chess set"],
    Category.GARDEN: ["spade", "lantern"],
    Category.KITCHEN: ["teapot", "pan"],
}
ORDERS = 250_000


def main() -> None:
    random = Random(5)
    customers: list[Customer] = []
    for last in ["Berg", "Costa", "Dubois", "Eriksen", "Fuchs", "Grant", "Haas", "Ito", "Jansen", "Kaya"]:
        for first in ["Aiko", "Ben", "Clara", "David", "Elif", "Femi", "Greta", "Hugo"]:
            country = list(TAXES)[random.below(len(TAXES))]
            tier = list(Tier)[random.below(len(Tier))]
            customers.append(Customer(len(customers), f"{first} {last}", country, tier))
    products: list[Product] = []
    for category, titles in TITLES.items():
        for title in [f"{size} {title}" for title in titles for size in ("small", "classic", "folding", "large")]:
            price, weight = 499 + random.below(60) * 100, 100 + random.below(30) * 50
            products.append(Product(f"P{len(products):03}", title, category, price, weight))
    discounts: list[Discount] = [LoyaltyDiscount(), BulkDiscount(5, 10)]
    discounts += [SeasonDiscount(Category.GARDEN, {3, 4, 5}, 15), SeasonDiscount(Category.GAMES, {11, 12}, 8)]
    shop = Shop(products, discounts)
    for number in range(ORDERS):
        order = Order(customers[random.below(len(customers))], number * 12 // ORDERS + 1)
        for _ in range(random.below(4) + 1):
            order.items.append(Item(products[random.below(random.below(len(products)) + 1)], random.below(6) + 1))
        shop.accept(order)
    report(shop)


main()
