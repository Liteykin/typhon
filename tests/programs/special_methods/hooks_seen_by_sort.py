"""The order in which a list asks its items is part of what a program can see."""

import random


class Card:
    seen: list[str] = []

    def __init__(self, value: int, place: int) -> None:
        self.value = value
        self.place = place

    def __lt__(self, other: "Card") -> bool:
        Card.seen.append(f"{self.place}<{other.place}")
        return self.value < other.value


def look(values: list[int], reverse: bool) -> str:
    cards = [Card(value, place) for place, value in enumerate(values)]
    Card.seen = []
    cards.sort(reverse=reverse)
    return f"{[card.place for card in cards]} {' '.join(Card.seen)}"


random.seed(5)
for most in [1, 2, 3, 10, 1000]:
    for count in [0, 1, 2, 3, 5, 8, 13, 31, 63]:
        print(look([random.randrange(most) for _ in range(count)], count % 2 == 0))
print(look([3, 2, 1, 1, 0], False), look([1, 1, 1, 0, 0, 5], True))
