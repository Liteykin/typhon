"""Reads lines of sales, groups and sums them, prints a table."""
from dataclasses import dataclass

LINES = [
    "2024-01-05,north,apples,10,1.5",
    "2024-01-06,south,pears,3,2.25",
    "2024-02-01,north,pears,7,2.25",
    "bad line",
    "2024-02-03,west,apples,x,1.5",
    "2024-02-10,south,apples,20,1.4",
]


@dataclass
class Sale:
    date: str
    region: str
    product: str
    count: int
    price: float

    @property
    def amount(self):
        return self.count * self.price

    @property
    def month(self):
        return self.date[:7]


def parse(line):
    fields = line.split(",")
    if len(fields) != 5:
        return None
    date, region, product, count, price = fields
    return Sale(date, region, product, int(count), float(price))


def read(lines, on_error):
    sales = []
    for number, line in enumerate(lines, start=1):
        try:
            sale = parse(line)
        except ValueError as problem:
            on_error(number, str(problem))
            continue
        if sale is None:
            on_error(number, "wrong number of fields")
        else:
            sales.append(sale)
    return sales


def group(sales, key):
    groups = {}
    for sale in sales:
        groups.setdefault(key(sale), []).append(sale)
    return groups


def table(rows, header):
    widths = [max(len(str(row[i])) for row in rows + [header]) for i in range(len(header))]
    lines = []
    for row in [header] + rows:
        lines.append(" | ".join(str(cell).ljust(width) for cell, width in zip(row, widths)))
    lines.insert(1, "-+-".join("-" * width for width in widths))
    return lines


def main():
    problems = []
    sales = read(LINES, lambda number, text: problems.append(f"line {number}: {text}"))
    rows = []
    for region, some in sorted(group(sales, lambda s: s.region).items()):
        total = sum(s.amount for s in some)
        rows.append([region, str(len(some)), f"{total:.2f}"])
    for line in table(rows, ["region", "sales", "total"]):
        print(line)
    months = group(sales, key=lambda s: s.month)
    print({month: round(sum(s.amount for s in some), 2) for month, some in months.items()})
    best = max(sales, key=lambda s: s.amount)
    print(best.product, best.amount, problems)


main()
