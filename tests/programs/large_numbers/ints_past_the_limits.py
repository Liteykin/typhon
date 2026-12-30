"""Past 64 bits, the outermost numbers of a range stand for everything beyond them."""


def share(i: int) -> int:
    return i**2 // i**3 or 2


def shares(first: int) -> float:
    total = 0.0
    for i in range(first, first + 2, 2):
        total += ((i**2 // (i**3 or 3)) or 2) ** -3
    return total


def limited(n: int) -> int:
    big = abs(n) * 4
    if big != 9223372036854775807:
        return big + 1
    return 0


def lowest(n: int) -> bool:
    a = -abs(n) * 4 - 9223372036854775808
    b = a - 1
    return a == b


for n in [9223372036854775805, 3037000500, 1, -9223372036854775807]:
    print(share(n), limited(n), lowest(n))
print(shares(9223372036854775805))
