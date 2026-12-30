"""`list.index` between two places."""

from dataclasses import dataclass


@dataclass
class P:
    x: int
    y: float = 0.5


big = 2**70
nan = float("nan")
ints = [1, 2, 3, 1, 5, 1] * 20
floats = [0.5, 2.0, 0.0, -0.0, 2.0] * 15
words = ["a", "b", "c", "a"]
bools = [True, False, False, True]
pairs = [(1, "a"), (2, "b"), (1, "a")]
points = [P(1), P(2), P(1), P(3)]
maybe = [1, None, 3, None]
nans = [1.0, nan, 2.0, 1.0]
for start in [0, 1, 4, 40, 119, 120, 500, -1, -3, -119, -200, 2**62, -(2**62)]:
    if start > 2**60:
        start *= 1000
    elif start < -(2**60):
        start *= 1000
    try:
        print(ints.index(1, start))
        print(floats.index(2.0, start), floats.index(0.0, start))
        print(words.index("a", start))
        print(bools.index(True, start))
        print(pairs.index((1, "a"), start))
        print(points.index(P(1), start))
        print(maybe.index(None, start))
        print(nans.index(1.0, start))
    except ValueError as error:
        print(start, error)
    for stop in [0, 1, 2, 3, 5, 77, 119, 130, -1, -2, 2**62, -(2**62)]:
        if abs(stop) > 2**60:
            stop *= 1000
        try:
            print(ints.index(5, start, stop))
            print(floats.index(-0.0, start, stop))
            print(words.index("b", start, stop))
            print(bools.index(False, start, stop))
            print(pairs.index((2, "b"), start, stop))
            print(points.index(P(2), start, stop))
            print(maybe.index(3, start, stop))
        except ValueError as error:
            print(start, stop, error)
print(ints.index(1, 1), 1 in ints, big in ints, 2.0 in floats, 7 in ints, None in maybe, P(3) in points)
try:
    print(ints.index(big, 2, big))
except ValueError as error:
    print(error)
places: list[int] = []
at = -1
try:
    while True:
        at = ints.index(1, at + 1)
        places.append(at)
except ValueError:
    print(places)
ints.remove(5)
print(ints, ints.count(5), floats.count(2.0))
