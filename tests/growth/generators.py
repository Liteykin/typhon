"""Many generators, and loops over them."""

from collections.abc import Iterator

total = 0


# Repeated:
def rows_0(count: int) -> Iterator[int]:
    for number in range(count):
        yield number + 0


def sum_0(count: int) -> int:
    return sum(row * 2 for row in rows_0(count))


for row in rows_0(3):
    total += row
total += sum_0(2)
# Once:
print(total)
