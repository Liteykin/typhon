"""Indexes from both ends, right at the edges and just beyond them, and lists that get shorter
between two looks at the same place.
"""


def at(xs: list[int], i: int) -> int:
    return xs[i]


def twice(xs: list[int], i: int) -> int:
    first = xs[i]
    xs[i] = first + 1
    return first * 100 + xs[i]


def shorter(xs: list[int], i: int) -> int:
    first = xs[i]
    xs.pop()
    return first * 100 + xs[i]


def longer(xs: list[int], i: int) -> int:
    first = xs[i]
    xs.append(77)
    return first * 100 + xs[i]


def one_of_two(xs: list[int], i: int, first: bool) -> int:
    total = 0
    if first:
        total = xs[i]
    total = total * 10 + xs[i]
    if not first:
        total = total * 10 + xs[i]
    return total


def letters(text: str, i: int) -> str:
    return text[i] + text[-i] + text[i]


def around(xs: list[int]) -> int:
    total = 0
    for i in range(-len(xs), len(xs)):
        total = total * 7 + xs[i] - xs[i - 1 if i > 0 else i]
    return total


def smooth(xs: list[int], rounds: int) -> list[int]:
    for _ in range(rounds):
        for i in range(-1, len(xs) - 1):
            xs[i] = (xs[i - 1] + xs[i] + xs[i + 1]) // 3
    return xs


def swap(xs: list[int], i: int, j: int) -> None:
    xs[i], xs[j] = xs[j], xs[i]


def tried(xs: list[int], i: int) -> str:
    try:
        return str(xs[i])
    except IndexError as error:
        return str(error)


def set_tried(xs: list[int], i: int) -> str:
    try:
        xs[i] = 5
        return str(xs)
    except IndexError as error:
        return str(error)


def large(xs: list[int], i: int, by: int) -> int:
    try:
        return xs[i * by]
    except IndexError:
        return -1


xs = [10, 20, 30, 40]
print([at(xs, i) for i in range(-4, 4)])
print([twice(xs[:], i) for i in range(-4, 4)])
print([shorter(xs[:], i) for i in range(-3, 3)], [longer(xs[:], i) for i in range(-4, 4)])
print([one_of_two(xs, i, i % 2 == 0) for i in range(-4, 4)])
print([letters("añ日z", i) for i in range(-3, 4)])
print(around(xs), around([]), smooth([5, 80, 3, 41, 7], 3))
for i in range(-4, 4):
    swap(xs, i, -i if i != -4 else 3)
print(xs)
print([tried(xs, i) for i in (-6, -5, -4, 3, 4, 5, 2**62, -(2**62), 2**63 - 1, -(2**63))])
print([set_tried(xs[:], i) for i in (-6, -5, -4, 3, 4, 5)], tried([], 0), tried([], -1))
print([large(xs, i, 2**40) for i in (0, 1, -1, 2**22, 2**23, 2**24, -(2**24), 2**62)])
for wrong in (4, -5):
    try:
        print(at(xs, wrong))
    except IndexError as error:
        print("caught:", error)
try:
    print(shorter(xs, 3))
except IndexError as error:
    print("shorter:", error, xs)


# Without a `try` around it in the same function an index is tested in another way. This one calls
# itself, so it stays a function of its own.
def deep(xs: list[int], i: int, depth: int) -> int:
    if depth > 0:
        return deep(xs, i, depth - 1) + depth
    return xs[i] * 10 + xs[i]


def deep_set(xs: list[int], i: int, depth: int) -> int:
    if depth > 0:
        return deep_set(xs, i, depth - 1) + 1
    xs[i] += 100
    return xs[i]


for size in range(5):
    row = [7 * n + 1 for n in range(size)]
    for i in [*range(-6, 7), 1 << 62, -(1 << 62), 9223372036854775807, -9223372036854775807 - 1]:
        for depth in (0, 9):
            try:
                print(size, i, deep(row, i, depth), deep_set(row, i, depth), row)
            except IndexError as error:
                print(size, i, error, row)
