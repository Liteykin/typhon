"""Lists that a loop makes longer or shorter while nobody else knows them, and what happens when
somebody gets to know them in between.
"""


class Keeper:
    def __init__(self) -> None:
        self.kept: list[list[int]] = []

    def keep(self, xs: list[int]) -> None:
        self.kept.append(xs)

    def change(self) -> None:
        for xs in self.kept:
            xs.append(-1)
            xs.append(-2)


def add(xs: list[int], n: int) -> int:
    xs.append(n)
    return len(xs)


def plain(count: int) -> list[int]:
    out: list[int] = []
    for i in range(count):
        out.append(i)
        if i % 3 == 2:
            out.append(out.pop() * 2)
        if i % 5 == 4:
            out.pop()
    return out


def passed_on(count: int) -> list[int]:
    out: list[int] = []
    for i in range(count):
        out.append(i)
        if i % 4 == 1:
            out.append(add(out, 100 + i))
        out.append(len(out))
    return out


def with_other_name(count: int) -> tuple[list[int], int]:
    out: list[int] = []
    other = out
    for i in range(count):
        out.append(i)
        other.append(i * 10)
        if i == count // 2:
            other = [7]
    return out, len(other)


def kept_later(count: int) -> int:
    keeper = Keeper()
    total = 0
    for i in range(count):
        xs: list[int] = []
        for j in range(i):
            xs.append(j)
            if j == 3:
                keeper.keep(xs)
            if j > 3:
                keeper.change()
        total = total * 31 % 1_000_003 + sum(xs) + len(xs)
    return total


def cleared(count: int) -> list[int]:
    out: list[int] = []
    sizes: list[int] = []
    for i in range(count):
        out.append(i)
        if len(out) == 6:
            sizes.append(sum(out))
            out.clear()
        elif i % 7 == 0:
            out += [i, i]
        elif i % 11 == 0:
            out[1:2] = [5, 5, 5]
    return sizes + out


def texts(count: int) -> list[str]:
    out: list[str] = []
    for i in range(count):
        out.append("number " + str(i))
        if i % 3 == 0:
            last = out.pop()
            out.append(last + "!")
        if i % 4 == 3:
            del out[0]
        if i % 5 == 4:
            out.insert(0, out.pop())
    return out


def lists(count: int) -> list[list[int]]:
    rows: list[list[int]] = []
    for i in range(count):
        row: list[int] = []
        rows.append(row)
        for j in range(i):
            row.append(j)
            rows[0].append(i)
    return rows


def too_large(xs: list[int]) -> int:
    seen: list[int] = []
    product = 1
    for x in xs:
        seen.append(x)
        product *= x
        if len(seen) > 3:
            seen.pop()
            seen.append(len(seen))
    seen.append(9)
    return product + len(seen) * 1000 + sum(seen)


def until_empty(xs: list[int]) -> tuple[int, int]:
    stack: list[int] = []
    for x in xs:
        stack.append(x)
    total = 0
    try:
        while True:
            total = total * 3 + stack.pop()
            if total % 7 == 0:
                stack.append(1)
    except IndexError:
        stack.append(total)
    return total % 1_000_003, len(stack)


def in_order(xs: list[int]) -> list[int]:
    small: list[int] = []
    large: list[int] = []
    for x in xs:
        if x % 2:
            small.append(x)
        else:
            large.append(x)
        if len(small) > len(large) + 1:
            small, large = large, small
    small.sort()
    large.reverse()
    small.extend(large)
    for x in large:
        small.append(x + len(small))
    return small


print(plain(0), plain(40))
print(passed_on(12))
print(with_other_name(9), with_other_name(0))
print(kept_later(12))
print(cleared(50))
print(texts(23))
print(lists(5))
print(too_large([3, 4, 5, 6, 7]), too_large([10**6] * 9))
print(until_empty([5, 9, 2, 14, 3]), until_empty([]))
print(in_order([i * 7 % 23 for i in range(20)]))
print(len(plain(200_000)), [len(row) for row in lists(60)][:3])
