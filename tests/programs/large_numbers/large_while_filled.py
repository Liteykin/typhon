"""Numbers that look like the address of a larger one, while something gets its first items."""

import sys

one = len(sys.argv)
low = -(2**63) * one


def grow(count: int, big: int) -> list[int]:
    return [low + i if i < count else big * i for i in range(count * 2)]


def pick(count: int) -> list[int]:
    return [x for x in [low + i * i for i in range(count)] if x % 3 != 1]


print(grow(9, 2**62), grow(3, 2**40), pick(9))
xs = [low + i for i in range(20)]
xs.append(low * 2)
print(xs, sum(xs), xs.index(low + 7), xs.count(low), low + 19 in xs, low - 1 in xs)
table = {low + i: low + i * 2 for i in range(12)}
table[low * 2] = 1
del table[low + 3]
table[5] = low * 3
print(table, low + 3 in table, table[low + 4])
pairs = [(low + i, i) for i in range(5)]
pairs.append((1, low - 1))
print(pairs, max(pairs), sorted(pairs, reverse=True))
unique = {low + i % 7 for i in range(20)}
unique.add(low - 5)
print(sorted(unique), low + 6 in unique, low + 7 in unique)
for i in range(3):
    xs[i], xs[-i - 1] = xs[-i - 1], xs[i]
print(xs[:4], xs[-4:])
values = [low + 5] * 3 + [0] * 4
values += [low - 1]
values[1:3] = values[-2:]
print(values, [v - low for v in values])
