"""Pairs with a certain sum, found with a dictionary."""


def pairs(numbers: list[int], target: int) -> int:
    seen: dict[int, int] = {}
    found = 0
    for i, n in enumerate(numbers):
        other = seen.get(target - n)
        if other is not None:
            found += i - other
        seen[n] = i
    return found


def main() -> None:
    numbers = [i * 7919 % 1000003 for i in range(200_000)]
    total = 0
    for target in range(900_000, 900_010):
        total += pairs(numbers, target)
    print(total)


main()
