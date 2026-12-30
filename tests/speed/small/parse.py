"""Splits a text at its commas and reads the numbers."""


def total_of(text: str) -> int:
    total = 0
    for part in text.split(","):
        total += int(part)
    return total


text = ",".join([str(i * 7919 % 1_000_003) for i in range(500_000)])
print(sum(total_of(text) for _ in range(5)))
