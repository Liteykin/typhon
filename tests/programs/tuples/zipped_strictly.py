"""With `strict=True`, `zip` complains about a side that ends too early."""

import sys

one = len(sys.argv)
a = [one, 2, 3]
b = ["x", "y", "z"]
c = (1.5, 2.5, 3.5)
for x, name in zip(a, b, strict=True):
    print(x, name)
print(list(zip(a, b, c, strict=True)), list(zip(a, b, strict=False)), list(zip(a, strict=True)))
print(
    {k: v for k, v in zip(b, a, strict=True)},
    dict(zip(b, a, strict=True)),
    sum(x * y for x, y in zip(a, a, strict=True)),
)
print(list(zip(a, b, "abc", range(3), strict=True)), all(x == y for x, y in zip(a, a, strict=True)))
for left, right in [(a, a[:2]), (a[:2], a), ([], a), (a, []), ([], [])]:
    try:
        for x, y in zip(left, right, strict=True):
            print(x, y, end="; ")
        print("done")
    except ValueError as e:
        print(e)
    try:
        print(list(zip(left, a[:2], right, strict=True)))
    except ValueError as e:
        print(e)
    try:
        print(list(zip(left, left, a[:2], right, strict=True)))
    except ValueError as e:
        print(e)
for x, y in zip(a, a[1:], strict=True):
    if y == 3:
        break
