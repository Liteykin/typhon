"""Pairs with a certain sum, found with a dictionary."""


def pairs(numbers: list[int], target: int) -> int:
    assert 0 <= target <= 1_000_000_000_000
    seen: dict[int, int] = {}
    found = 0
    for i, n in enumerate(numbers):
        assert 0 <= n <= 1_000_000_000_000
        other = seen.get(target - n)
        if other is not None:
            assert 0 <= other <= i and found <= 1_000_000_000_000_000
            found += i - other
        seen[n] = i
    return found


def main() -> None:
    numbers = [i * 7919 % 1000003 for i in range(200_000)]
    total = 0
    for target in range(900_000, 900_010):
        found = pairs(numbers, target)
        assert 0 <= found <= 1_000_000_000_000_000
        total += found
    print(total)


main()
