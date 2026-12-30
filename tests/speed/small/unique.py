"""Finds what comes more than once, with sets of numbers and of texts."""


def numbers(xs: list[int]) -> int:
    seen: set[int] = set()
    twice: set[int] = set()
    for x in xs:
        if x in seen:
            twice.add(x)
        seen.add(x)
    return len(seen) * 3 + len(twice)


def texts(xs: list[str]) -> int:
    seen: set[str] = set()
    twice: set[str] = set()
    for x in xs:
        if x in seen:
            twice.add(x)
        seen.add(x)
    return len(seen) * 3 + len(twice)


def main() -> None:
    xs = [i * 7919 % 30_011 for i in range(60_000)]
    names = [f"key-{x}" for x in xs]
    total = 0
    for _ in range(20):
        total += numbers(xs) + texts(names)
    print(total)


main()
