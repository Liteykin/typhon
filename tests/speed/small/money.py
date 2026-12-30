"""Lines with amounts of money, joined into one text."""


def report(count: int) -> str:
    lines: list[str] = []
    for i in range(count):
        amount = i * 1.17 + 0.5
        lines.append(f"{i:05d} {amount:10.2f} {'even' if i % 2 == 0 else 'odd':<6}|")
    return "\n".join(lines)


total = 0
for _ in range(5):
    text = report(100_000)
    total += len(text) + text.count("7.")
print(total)
