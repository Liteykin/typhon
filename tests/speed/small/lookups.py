"""Failures of Python itself, caught in a loop: a missing key, a bad number, a far index."""


def number(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        return -1


def count(known: dict[str, int], words: list[str]) -> int:
    total = 0
    for word in words:
        try:
            total += known[word]
        except KeyError:
            total += 1
    return total


def at(items: list[int], index: int) -> int:
    try:
        return items[index]
    except IndexError:
        return 0


def main() -> None:
    words = ["one", "12", "three", "4", "five", "-6", "7x", "88"]
    known = {"one": 10, "three": 30, "five": 50}
    items = list(range(100))
    total = 0
    for i in range(200_000):
        for word in words:
            total += number(word)
        total += count(known, words)
        total += at(items, i % 150)
    print(total)


main()
