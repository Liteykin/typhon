"""Thousands of random changes, each compared with the same change of a list."""

from collections import deque
from random import Random


class Tag:
    def __init__(self, number: int) -> None:
        self.number = number

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Tag) and self.number == other.number

    def __repr__(self) -> str:
        return f"<{self.number}>"


def turned(xs: list[Tag], n: int) -> list[Tag]:
    n = n % len(xs) if xs else 0
    return xs[len(xs) - n :] + xs[: len(xs) - n]


def round(random: Random, limit: int | None, steps: int) -> None:
    d: deque[Tag] = deque(maxlen=limit)
    xs: list[Tag] = []
    most = 1000 if limit is None else limit
    log = 0
    for step in range(steps):
        kind = random.randrange(14)
        tag = Tag(random.randrange(20))
        place = random.randint(-len(xs) - 2, len(xs) + 2)
        if kind < 3:
            d.append(tag)
            xs.append(tag)
            xs = xs[max(len(xs) - most, 0) :]
        elif kind < 5:
            d.appendleft(tag)
            xs.insert(0, tag)
            xs = xs[:most]
        elif kind == 5 and xs:
            log += d.pop().number - xs.pop().number
        elif kind == 6 and xs:
            log += d.popleft().number - xs.pop(0).number
        elif kind == 7:
            n = random.randint(-30, 30)
            d.rotate(n)
            xs = turned(xs, n)
        elif kind == 8:
            try:
                d.insert(place, tag)
                xs.insert(place, tag)
            except IndexError as error:
                log += len(str(error))
        elif kind == 9:
            try:
                del d[place]
                del xs[place]
            except IndexError as error:
                log += len(str(error))
        elif kind == 10:
            try:
                d.remove(tag)
                xs.remove(tag)
            except ValueError as error:
                log += len(str(error))
        elif kind == 11:
            more = [Tag(random.randrange(20)) for _ in range(random.randrange(4))]
            if random.random() < 0.5:
                d.extend(more)
                xs.extend(more)
                xs = xs[max(len(xs) - most, 0) :]
            else:
                d.extendleft(more)
                xs = (more[::-1] + xs)[:most]
        elif kind == 12:
            d.reverse()
            xs.reverse()
        elif xs:
            place = random.randrange(-len(xs), len(xs))
            d[place] = tag
            xs[place] = tag
            log += d.index(tag) * 7 + d.count(tag) - xs.index(tag) * 7 - xs.count(tag)
        if list(d) != xs or len(d) != len(xs) or (tag in d) != (tag in xs):
            print("different", step, d, xs)
            return
    print(limit, log, d, d == deque(xs), list(reversed(d)) == xs[::-1])


random = Random(2026)
for limit in (None, None, 0, 1, 3, 8, 9, 40):
    round(random, limit, 700)
