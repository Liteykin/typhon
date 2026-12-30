"""Numbers beyond 64 bits in lists, and those that look like the address of one there."""

import sys

one = len(sys.argv)
low = -(2**63) * one
numbers = [
    2**62 - one,
    2**62 * one,
    2**63 - one,
    2**63 * one,
    2**64 * one,
    2**100 + one,
    -(2**62) * one,
    -(2**62) - one,
    low,
    low + 1,
    low + 2**47,
    low + 2**48 - 1,
    low + 2**48,
    low - 1,
    -(2**64) * one,
    -(2**100) * one,
    0,
    one,
    -one,
]

print(numbers)
print(sorted(numbers))
print(sorted(numbers, reverse=True))
print(sum(numbers), min(numbers), max(numbers))
for x in numbers:
    print(numbers.index(x), numbers.count(x), x in numbers, x + 1 in numbers, end=";")
print()
print(numbers == list(numbers), numbers != numbers[1:], numbers[2:9], numbers[::-3])
print(numbers + numbers[3:5], (numbers[3:6] * 3))
other = numbers.copy()
other.extend(numbers[:4])
other.insert(2, 2**77 * one)
print(other.pop(), other.pop(0), other.pop(3), len(other))
other.remove(2**100 + one)
other.reverse()
print(other)
del other[2]
other[1:3] = [2**90, 5]
print(other)
other.clear()
other.append(2**65 + one)
print(other)


facts = [1]
for i in range(1, one + 29):
    facts.append(facts[-1] * i)
total = 0
for value in facts:
    total += value
print(total)
print(facts[-1], facts[20], facts[21], facts[25] % 1000007)


def fibs(count: int) -> list[int]:
    out = [0, 1]
    while len(out) < count:
        out.append(out[-1] + out[-2])
    return out


def last(items: list[int]) -> int:
    return items[len(items) - 1]


def change(items: list[int], by: int) -> None:
    for i in range(len(items)):
        items[i] = items[i] * by


def is_first(items: list[int], x: int) -> bool:
    return items[0] == x


found = fibs(120)
print(last(found), found[90], found[92], found[93])
change(found, 3)
print(last(found), found[90], found[92], found[93], is_first(found, 0))
found = [1]
small = [1, 2, 3]
change(small, 10**9)
print(small[0], small[1], small[2])
change(small, 10**9)
print(small[0], small[1], small[2])
change(small, 10**9)
print(small[0], small[1], small[2], is_first(small, 10**27))
low = -(2**63) + one - one
near = [low, low + 5, low + 2**48 - 1, low + 2**48, 7]
for value in near:
    print(value)
near[4] = 2**64 + one
for value in near:
    print(value)
near[4] = 5
for value in near:
    print(value)
