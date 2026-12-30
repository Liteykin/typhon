"""Pairs of objects that own each other: only a search for circles can give them back."""


class Node:
    def __init__(self, number: int) -> None:
        self.number = number
        self.other: Node | None = None


def main(rounds: int) -> None:
    assert rounds <= 1_000_000_000
    total = 0
    for number in range(rounds):
        a, b = Node(number), Node(number + 1)
        a.other, b.other = b, a
        total += a.number
    print(total)


main(3_000_000)
