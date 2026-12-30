"""Reads a table from text, changes it, and writes it again."""


def table(count: int) -> str:
    rows = [f"{i},name{i % 100},{i * 37 % 1000},city{i % 7}" for i in range(count)]
    return "\n".join(rows)


def summary(text: str) -> tuple[dict[str, int], str]:
    totals: dict[str, int] = {}
    out: list[str] = []
    for line in text.splitlines():
        number, name, amount, city = line.split(",")
        totals[city] = totals.get(city, 0) + int(amount)
        if int(number) % 2 == 0:
            out.append(name.upper() + ";" + city + ";" + amount)
    return totals, "\n".join(out)


text = table(100_000)
size = 0
for _ in range(5):
    totals, again = summary(text)
    size += len(again) + totals["city3"]
print(size)
