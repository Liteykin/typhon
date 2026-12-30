"""Everything that lists can do, and where Python's rules are easy to get wrong."""

from math import inf, sqrt


def show(xs: list[int]) -> None:
    print(len(xs), xs, sum(xs), xs == [], not xs)


def index_both_ways(xs: list[int]) -> int:
    total = 0
    for i in range(len(xs)):
        total += xs[i] * 10 - xs[-1 - i]
    for i in range(-len(xs), 0):
        total += xs[i] * i
    return total


def primes(limit: int) -> list[int]:
    sieve = [True] * limit
    found: list[int] = []
    for n in range(2, limit):
        if sieve[n]:
            found.append(n)
            for multiple in range(n * n, limit, n):
                sieve[multiple] = False
    return found


def grid(rows: int, columns: int) -> list[list[float]]:
    return [[row / (column + 1) for column in range(columns)] for row in range(rows)]


def bubble(xs: list[float]) -> list[float]:
    xs = xs.copy()
    for end in range(len(xs) - 1, 0, -1):
        for i in range(end):
            if xs[i] > xs[i + 1]:
                last = xs[i]
                xs[i] = xs[i + 1]
                xs[i + 1] = last
    return xs


show([])
show([3, 1, 2])
numbers = [5, 3, 8]
numbers.append(1)
numbers.insert(0, 7)
numbers.insert(-1, 70)
numbers.insert(100, 700)
numbers.insert(-100, -700)
show(numbers)
print(numbers.pop(), numbers.pop(0), numbers.pop(-2), numbers.pop(1))
show(numbers)
numbers.sort()
show(numbers)
numbers.reverse()
show(numbers)
numbers[0] += 1
numbers[-1] *= -3
numbers[1] //= 2
show(numbers)
print(index_both_ways([4, 7, 1, 9]), index_both_ways([]))
print(primes(60), len(primes(2)))
print(grid(3, 4))

# A list can be changed while something else looks at it.
same = numbers
same += [1, 2]
same = same + [3]
show(numbers)
show(same)
numbers.extend(numbers)
numbers += numbers
show(numbers)
numbers.clear()
show(numbers)
growing = [1]
for x in growing:
    if x < 50:
        growing.append(x * 2)
        growing.append(x * 3 + 1)
print(growing)
shrinking = list(range(10))
for x in shrinking:
    shrinking.pop()
    print(x, end=" ")
print(shrinking)

# Lists in lists are shared, not copied.
row = [0] * 3
rows = [row] * 2 + [row.copy()]
rows[0][1] = 5
print(rows, rows[0] is rows[1], rows[1] is rows[2], rows[0] == rows[2])
deep = [[[1], [2, 3]], [[]]]
deep[0][1].append(4)
deep[1] += deep[0]
print(deep, len(deep[1]), deep[-1][0], [[1], [2]] == [[1], [2]], [[1], [2]] != [[1], [3]])

# Comparisons, tests, and the numbers that aren't like others.
print(3 in [1, 2, 3], 4 not in [1, 2, 3], 1.0 in [0.5, 1.0], [1, 2] in [[1], [1, 2]], True in [False])
print([0.0] == [-0.0], 0.0 in [-0.0], [1.5, -0.0, 1e300, inf], 2**70 in [1, 2])
floats = [2.5, -1.0, 0.0, -0.0, 1e-9, inf, -inf]
print(sorted(floats), min(floats), max(floats), bubble(floats) == sorted(floats))
print(sorted([True, False, True]), min([4, 2, 9]), max([4, 2, 9]), sum([True, False, True]))
# Python keeps track of what rounding loses.
print(sum([0.1] * 10, 0.0), sum([1e16, 1.0, -1e16], 0.0), sum([1, 2, 3], 10))

# Comprehensions have variables of their own.
x = 99
print([x * x for x in range(6)], [x for x in range(20) if x % 7 == 3], x)
print([sqrt(n) for n in [4, 9, 16]], [len(xs) for xs in deep])
print([1, 2] * 0, [1, 2] * -1, [1, 2] * 3, [[]] * 2, list(range(5, 0, -2)), list([1.5]))
large = [k % 10 for k in range(100_000)]
print(len(large), sum(large), large[99_999], max(large))
