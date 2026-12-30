"""The greatest common divisor by dividing again and again."""


def gcd(a: int, b: int) -> int:
    while b != 0:
        rest = a % b
        a = b
        b = rest
    return a


def total(limit: int) -> int:
    result = 0
    for a in range(1, limit):
        for b in range(1, a):
            result += gcd(a, b)
    return result


print(total(1500))
