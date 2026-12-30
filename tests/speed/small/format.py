"""Numbers in three formats in an f-string."""


def line(number: int, value: float) -> str:
    return f"{number:>8}: {value:.2f} ({number:x})"


total = 0
for i in range(1_000_000):
    total += len(line(i, i * 1.5))
print(total)
