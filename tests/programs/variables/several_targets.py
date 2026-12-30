"""`a, b = whole = value` and its relatives: one value, and each target gets it in turn."""

import sys


class Box:
    def __init__(self) -> None:
        self.both = (0, 0)
        self.items = [0, 0, 0]


def pair(n: int) -> tuple[int, str]:
    print("made")
    return n, "x" * n


def main(count: int) -> None:
    number, text = both = pair(count)
    print(number, text, both)
    whole = first, second = pair(2)
    print(whole, first, second)
    a = b, c = d = [count, 2]
    print(a, b, c, d, a is d)
    d.append(5)
    print(a)
    (e, f), g = h = (1, 2), 3
    print(e, f, g, h)
    i, *j = k = "abc"
    print(i, j, k)
    box = Box()
    box.both = l, m = 4, 5
    print(box.both, l, m)
    n, box.items[1] = box.items[2], o = p = 7, 8
    print(n, box.items, o, p)
    index = 0
    index, box.items[index] = q = 2, 9
    print(index, box.items, q)
    matched, _, _ = outcome = (True, 1, 2)
    print(matched, outcome)
    x, y = y, x = 1, 2
    print(x, y)
    try:
        r, s = t = [1, 2, 3][: count + 2]
        print(r, s, t)
    except ValueError as error:
        print(error)
    for u, v in [w := (1, 2)]:
        print(u, v, w)
    s1, s2 = all_of = sorted("ba")
    print(s1, s2, all_of)


top, bottom = edges = 1, 2
main(len(sys.argv))
print(top, bottom, edges)
