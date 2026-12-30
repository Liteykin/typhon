"""Unpacking, patterns, slices and the usual functions with a class below `list`."""


class Bag(list[int]):
    pass


b = Bag([1, 2])
x, y = b
print(x, y)
first, *rest = b
print(first, rest)
match b:
    case [1, z]:
        print("two", z)
match b:
    case Bag():
        print("bag")
print([*b, 3], (*b,), {*b}, b[0:1], b[::-1], b + [3], [0] + b, b * 2, sorted(b), list(reversed(b)))
b += [4]
print(b, type(b).__name__, type(b + b).__name__, type(b[:]).__name__)
b.sort(key=lambda v: -v)
print(b, b.index(4), b.count(1), 4 in b, bool(b), bool(Bag()))
del b[0]
b[0] = 9
b[1:] = [5, 6]
print(b, b == [9, 5, 6], [9, 5, 6] == b, b != Bag([9, 5, 6]), 0 < b[0] < 10, any(b), all(b), sum(b), max(b), min(b))
for i, v in enumerate(b):
    print(i, v, end=" ")
print()
print(list(zip(b, b)), list(map(str, b)), "-".join(str(v) for v in b), f"{b}", str(b), repr(b))
b.clear()
print(b, len(b), not b)
try:
    b.pop()
except IndexError as e:
    print("error", e)
try:
    print(b[3])
except IndexError as e:
    print("error", e)
