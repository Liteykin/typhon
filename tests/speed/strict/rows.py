"""Reads a table from text, changes it, and writes it again."""


def table(count: int) -> str:
    assert count <= 100_000_000_000_000_000
    rows = [f"{i},name{i % 100},{i * 37 % 1000},city{i % 7}" for i in range(count)]
    return "\n".join(rows)


def summary(text: str) -> tuple[dict[str, int], str]:
    totals: dict[str, int] = {}
    out: list[str] = []
    for line in text.splitlines():
        try:
            number, name, amount, city = line.split(",")
            more, place = int(amount), int(number)
        except ValueError:
            continue
        before = totals.get(city, 0)
        assert 0 <= more <= 1_000_000_000 and 0 <= before <= 1_000_000_000_000
        totals[city] = before + more
        if place % 2 == 0:
            out.append(name.upper() + ";" + city + ";" + amount)
    return totals, "\n".join(out)


text = table(100_000)
size = 0
for _ in range(5):
    totals, again = summary(text)
    third = totals.get("city3", 0)
    assert 0 <= third <= 1_000_000_000_000
    size += len(again) + third
print(size)
