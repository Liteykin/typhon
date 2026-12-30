"""Counts numbers in a dictionary with keys all over the place."""


def main() -> None:
    counts: dict[int, int] = {}
    x = 1
    for _ in range(3_000_000):
        x = x * 1103515245 % 2147483647
        key = x % 10007
        before = counts.get(key, 0)
        assert 0 <= before <= 1_000_000_000
        counts[key] = before + 1
    print(len(counts), max(counts.values(), default=0))


main()
