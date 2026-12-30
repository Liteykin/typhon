"""Lists in a dictionary, made by `setdefault`."""


def main() -> None:
    total = 0
    for size in range(1, 21):
        groups: dict[int, list[int]] = {}
        for i in range(50_000):
            groups.setdefault(i * 31 % (size * 100), []).append(i)
        for key, group in groups.items():
            total += key * len(group) + group[-1]
    print(total)


main()
