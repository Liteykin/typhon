"""`zip` over generators, `count` and objects with `__next__`: who is asked first, and who is closed."""

from collections import deque
from collections.abc import Iterator
from heapq import merge
from itertools import chain, count, cycle, repeat, tee


def letters(text: str) -> Iterator[str]:
    print("start", text)
    try:
        for letter in text:
            print("give", letter)
            yield letter
    finally:
        print("end", text)


class Down:
    def __init__(self, n: int) -> None:
        self.n = n

    def __iter__(self) -> "Down":
        return self

    def __next__(self) -> int:
        print("next", self.n)
        if self.n == 0:
            raise StopIteration
        self.n -= 1
        return self.n


for number, letter in zip(count(1), "abc"):
    print(number, letter)
print(list(zip("abcd", count(5), [True, False, True])))
print(dict(zip(["a", "b"], repeat(0))), list(zip(range(5), cycle("xy"))))
print(list(zip([1, 2, 3], (n * n for n in range(10)))), list(zip((n * n for n in range(10)), [1, 2, 3])))
for a, b in zip(letters("abc"), [1, 2]):
    print(a, b)
for b, a in zip([1, 2], letters("abc")):
    print(b, a)
for b, a in zip([1, 2, 3, 4], letters("ab")):
    print(b, a)
for down, other in zip(Down(3), Down(2)):
    print(down, other)
print(sum(a * b for a, b in zip(Down(2), Down(3))))
total = 0
for x, y, z in zip([1, 2, 3, 4], letters("xyz"), Down(5)):
    if y == "y":
        continue
    total += x * z
    if x == 3:
        break
print(total)
for i, (p, q) in enumerate(zip(count(), letters("pq"))):
    print(i, p, q)
print(list(zip(deque([1, 2, 3]), "ab")), list(zip("ab", deque([1, 2, 3]))))
print(max(zip(chain([1, 5], [3]), count())), sorted(zip(count(), "ba"), key=lambda pair: pair[1]))
print(next(zip(count(3), "a")), len([1 for _ in zip(count(), "abc")]))
xs = [1, 2]
for x, n in zip(xs, count()):
    if len(xs) < 5:
        xs.append(x + n)
print(xs)
one_two, both = tee([1, 2, 3])
print(next(one_two), next(one_two), next(both), list(zip(one_two, both)), next(one_two, None))
first, second = tee("abcd")
next(second, None)
print([x + y for x, y in zip(first, second)])
one, two, three = tee(range(3), 3)
print(list(one), sum(two), max(three))
many = tee([5, 6], 4)
print(len(many), [next(each) for each in many], list(many[0]), list(many[0]))
print(list(merge([1, 4, 7], [2, 5], [0, 9])), list(merge([], [3], [])), list(merge(["b", "a"], ["c"], reverse=True)))
print(list(merge(["a", "ccc"], ["bb", "dddd"], key=len)), sum(merge((1, 2), {3: "x"})))
for number in merge(range(0, 10, 3), range(0, 10, 4)):
    print(number, end=" ")
print()


def names() -> Iterator[str]:
    for name, number in zip(letters("mn"), count()):
        yield f"{name}{number}"


print(list(names()))
