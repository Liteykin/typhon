"""Everything that a list can do, in a class below it."""
import sys


class Stack(list[int]):
    limit = 3

    def push(self, n: int) -> None:
        self.append(n)

    def both(self, other: list[int]) -> list[int]:
        return self + other

    def halves(self) -> tuple[list[int], list[int]]:
        middle = len(self) // 2
        return self[:middle], self[middle:]


class Names(list[str]):
    pass


n = len(sys.argv)
s = Stack([3, 1, n + 1])
s.push(9)
s.extend([4, 5])
s.insert(0, 7)
print(s, len(s), s[0], s[-1], s[1:3], s[::-1], 9 in s, 99 not in s, bool(s), not s, s.limit)
s[0] = 8
s[1:3] = [0, 0, 0]
del s[-1]
print(s, s.index(9), s.count(0), s.pop(), s.pop(0), s)
s.sort()
print(s, sorted(s, reverse=True), sum(s), max(s), min(s), list(s), tuple(s), set(s) == {0, 9, 4}, [x * 2 for x in s])
s.sort(reverse=True)
s.reverse()
s.remove(0)
s += [n, n]
s *= 2
s[0] += 5
print(s, s + [1], s * 2, 2 * s, s.copy(), type(s.copy()).__name__, type(s).__name__, type(s + [1]).__name__)
print(s == [5, 9, 1, 1, 0, 9, 1, 1], s == Stack([1]), s != [1], [1] != s, s < [6], [6] > s, s >= [1], Stack([1]) < Stack([2]))
a, b, *rest = s
print(a, b, rest, [*s, 0], (*s, 1), {*s}, s.halves(), s.both([3]))
print(f"{s} {s!r} {str(s)} {len(s):>4}", str(Names(["a", "b"])), " ".join(Names(["a", "b"])))
for i, x in enumerate(s):
    print(i, x, end=" ")
for x, y in zip(s, s[1:]):
    print(x + y, end=" ")
for x in reversed(s):
    print(x, end=" ")
print(list(map(str, s)), any(s), all(s), list(filter(None, s)))
if s:
    print("some")
s.clear()
print(s, len(s), bool(s), s or "nothing", isinstance(s, list), isinstance(s, Stack))
nested: list[Stack] = [Stack([1, 2]), Stack(), Stack(range(3)), Stack(x for x in (4, 5)), Stack({6}), Stack((7, 8))]
print(nested, nested.index(Stack()), Stack([1, 2]) in nested, sorted(nested), max(nested))
nested[1].append(5)
print(nested[1], sum(len(x) for x in nested))
while nested[0]:
    print(nested[0].pop())
match nested[1]:
    case [x]:
        print("one", x)
    case _:
        print("other")
try:
    s[5]
except IndexError as error:
    print(error)
try:
    s.pop()
except IndexError as error:
    print(error)
