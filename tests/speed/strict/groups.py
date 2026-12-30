"""Lists in a dictionary, made by `setdefault`."""


def main() -> None:
    total = 0
    for size in range(1, 21):
        groups: dict[int, list[int]] = {}
        for i in range(50_000):
            groups.setdefault(i * 31 % (size * 100), []).append(i)
        for key, group in groups.items():
            assert 0 <= key <= 1_000_000 and 0 < len(group) <= 1_000_000
            last = group[-1]
            assert 0 <= last <= 1_000_000 and total <= 1_000_000_000_000_000
            total += key * len(group) + last
    print(total)


main()
