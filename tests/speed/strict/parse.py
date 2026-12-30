"""Splits a text at its commas and reads the numbers."""


def total_of(text: str) -> int:
    total = 0
    for part in text.split(","):
        try:
            number = int(part)
        except ValueError:
            number = 0
        assert 0 <= number <= 1_000_003
        total += number
    return total


text = ",".join([str(i * 7919 % 1_000_003) for i in range(500_000)])
total = 0
for _ in range(5):
    found = total_of(text)
    assert 0 <= found <= 1_000_000_000_000
    total += found
print(total)
