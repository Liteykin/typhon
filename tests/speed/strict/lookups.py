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
            value = known[word]
        except KeyError:
            value = 1
        assert -1_000_000 <= value <= 1_000_000
        total += value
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
            value = number(word)
            assert -1_000_000 <= value <= 1_000_000 and -1_000_000_000_000_000 <= total <= 1_000_000_000_000_000
            total += value
        found, item = count(known, words), at(items, i % 150)
        assert 0 <= found <= 1_000_000_000 and 0 <= item <= 1_000_000_000
        total += found + item
    print(total)


main()
