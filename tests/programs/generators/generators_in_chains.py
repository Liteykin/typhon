"""Generators over generators as arguments of others, and functions that are computed only once."""

from collections.abc import Callable
from itertools import chain, islice, takewhile
from functools import reduce
from collections import Counter, deque


def say(text: str) -> str:
    print("say", text)
    return text


def adder(n: int) -> Callable[[int], int]:
    print("adder", n)
    return lambda x: x + n


class Scale:
    def __init__(self, by: int) -> None:
        print("scale", by)
        self.by = by

    def on(self, x: int) -> int:
        return x * self.by


def main() -> None:
    f = adder(1)
    print(list(chain(map(adder(2), [1, 2, 3]), map(Scale(3).on, range(3)))))
    for x in chain(map(f, map(adder(5), [1, 2])), islice(map(adder(6), [1, 2, 3]), 2)):
        print(x)
    print(list(zip(map(adder(1), [1, 2]), [4, 5])))
    print(next(chain(map(adder(3), [1]), [5]), len(say("default"))))
    print(list(islice(map(adder(4), range(10)), 3)), list(takewhile(lambda n: n < 6, map(adder(3), range(9)))))
    print(sum(chain(map(adder(1), [1, 2]), map(Scale(7).on, [1])), len(say("start"))))
    print(reduce(lambda a, b: a * b, map(adder(1), [1, 2, 3]), 2), Counter(map(str.upper, "abca")).most_common(1))
    print(deque(list(map(adder(9), [1, 2, 3])), 2), sorted(chain(map(f, [3, 1]), [0]), key=adder(-3)))
    v = 1
    print(next(chain((x for x in [v, 5] if x != v), [9]), (v := 5)), v)
    print([list(chain([v], islice(map(adder(v), [1, 2]), 1))) for v in range(2)])
    print(max(chain(map(adder(1), [3, 4]), [2]), key=adder(2), default=len(say("empty"))))


main()


def nested(k: int) -> None:
    for x in chain((a + k for a in (b * k for b in (c + 1 for c in [1, 2]))), islice((d for d in (k, 7)), 1)):
        k += 1
        print(x, k)
    print([list(chain((y + n for y in (z * n for z in range(2))), [n])) for n in range(3)])
    for x in chain(islice((a for a in chain((b + k for b in [1, 2]), [k])), 2), (e * k for e in map(adder(k), [1]))):
        try:
            print(10 // (x - 6), x)
        except ZeroDivisionError as problem:
            print(problem, x, k)


nested(3)
