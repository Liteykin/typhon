"""`iter` and `next` for lists, texts, ranges, sets and dictionaries."""

from collections.abc import Iterator, Iterable


def chunks(xs: list[int], n: int) -> Iterator[list[int]]:
    it = iter(xs)
    while True:
        part: list[int] = []
        for x in it:
            part.append(x)
            if len(part) == n:
                break
        if not part:
            return
        yield part


class Peek:
    def __init__(self, items: Iterable[str]) -> None:
        self.items = iter(list(items))
        self.head: str | None = next(self.items, None)

    def pop(self) -> str:
        assert self.head is not None
        head, self.head = self.head, next(self.items, None)
        return head


def middle(xs: range) -> int:
    return xs[len(xs) // 2]


def evens(n: int) -> range:
    return range(0, n, 2)


print(list(chunks([1, 2, 3, 4, 5, 6, 7], 3)))
p = Peek("abc")
while p.head is not None:
    print(p.pop())
d = {"a": 1, "b": 2}
keys = iter(d)
print(next(keys), next(keys), next(keys, "none"))
ks = iter(d)
next(ks)
d["c"] = 3
try:
    next(ks)
except RuntimeError as e:
    print("changed", e)
xs = [1, 2, 3]
it = iter(xs)
print(next(it))
xs.append(4)
print(list(it), list(it))
back = reversed(xs)
print(next(back), next(back))
xs.clear()
print(next(back, -1))
text = iter("héy")
print(next(text), next(text), "".join(text))
s = iter({5})
print(next(s))
t = iter((1, 2, 3))
print(next(t), sum(t))
r = range(10)
print(r, len(r), r[3], r[-1], 5 in r, 10 in r, list(r), sum(r))
for i in r:
    if i > 2:
        break
    print(i)
print(middle(r), evens(7), list(evens(7)), evens(7) == range(0, 8, 2), evens(7) == range(0, 6, 2))
print(list(reversed(evens(9))), evens(9).index(4), evens(9).count(3))
try:
    print(r[10])
except IndexError as e:
    print(e)
try:
    q = range(1, 2, 0)
except ValueError as e:
    print(e)
sizes = [range(3), range(1, 5)]
print([len(x) for x in sizes], sizes)
same = iter(it)
print(next(same, None))
print(len(range(7)), len(range(7, 0, -2)), len(range(0, 7, -1)))
print([n for n in range(-3, 12) if n in range(9, -1, -3)])
