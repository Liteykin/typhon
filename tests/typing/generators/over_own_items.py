"""Classes with `__iter__`, and functions that go over their objects."""


class Countdown:
    def __init__(self, start):
        self.start = start

    def __iter__(self):
        n = self.start
        while n > 0:
            yield n
            n -= 1


class Deck:
    def __init__(self, cards):
        self.cards = cards

    def __iter__(self):
        return iter(self.cards)


def total(items):
    result = 0
    for item in items:
        result += item
    return result


def show(items):
    print(", ".join(str(item) for item in items))


def unique(items):
    seen = set()
    for item in items:
        if item not in seen:
            seen.add(item)
            yield item


print(total(Countdown(3)), total([1, 2]))
print(total(x for x in Countdown(4)))
show(Deck(["a", "b"]))
show(Countdown(2))
show(unique([1, 1, 2]))
show(unique("hello"))
show(unique(c for c in "aab"))
print(sorted(unique(Deck([3, 1, 3]).cards)))
