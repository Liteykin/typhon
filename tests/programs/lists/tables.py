"""Lists and tuples that are written out in the code, some of which can be a part of the program."""


def neighbors(size: int) -> int:
    total = 0
    for y in range(size):
        for x in range(size):
            for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
                if 0 <= x + dx < size and 0 <= y + dy < size:
                    total += (y + dy) * size + x + dx
    return total


def mixed(n: int) -> str:
    text = ""
    for a, b, c in ((1, 0.5, True), (-(2**63), -0.0, False), (2**63 - 1, float("inf"), True)):
        try:
            text += f"{a + n} {b * n} {c} "
        except OverflowError:
            text += "?"
    return text


def flags(n: int) -> int:
    count = 0
    for flag in [True, False, True, True, False]:
        if flag:
            count += n
    return count


def large(n: int) -> int:
    # The sum needs more than 64 bits, so the rest happens in the wide version.
    total = n
    for x in (2**62, 5, 2**62, 2**62, -7):
        total += x * 3
    return total


def changes(n: int) -> list[int]:
    xs = [3, 1, 2]
    xs[n % 3] += n
    ys = [1, 2, 3]
    ys.append(n)
    zs = [4, 5, 6]
    zs[0] = n
    return [xs[0], xs[1], xs[2], sum(ys), zs[0], zs[1], zs[2]]


def again(n: int) -> list[list[int]]:
    # Each round makes a new one, and all of them stay.
    kept: list[list[int]] = []
    for i in range(n):
        row = [1, 2, 3]
        kept.append(row)
        kept[-1][0] += i
    return kept


def picked(index: int) -> int:
    try:
        return (10, 20, 30)[index] + [7, 8][index]
    except IndexError as error:
        return -len(str(error))


def one_of_two(flag: bool, index: int) -> int:
    xs = [1, 2, 3]
    ys = [4, 5, 6]
    zs = xs if flag else ys
    zs[index] += 10
    return xs[index] * 100 + ys[index]


def many(n: int) -> int:
    xs = [0] * 1_000_000
    xs[0] = n
    xs[1] = 5
    return xs[0] + xs[1] + len(xs)


def is_same() -> bool:
    a = [1, 2]
    b = [1, 2]
    return a is b or a is not a or a != b


def lengths() -> int:
    xs = (1.5, 2.5)
    return len(xs) + len([1, 2, 3])


print(neighbors(1), neighbors(2), neighbors(7))
print(mixed(1), mixed(0), mixed(-1))
print(flags(3), flags(-1))
print(large(0), large(2**63 - 1), large(-(2**63)))
print(changes(0), changes(4), changes(-1))
print(again(3))
print([picked(i) for i in range(-4, 5)])
print(one_of_two(True, 0), one_of_two(False, 2), one_of_two(True, -1))
print(is_same(), lengths(), many(3))
