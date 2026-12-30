"""Whole numbers of any size, and every way to come from 64 bits to more."""

TOP = 9223372036854775807
BOTTOM = -9223372036854775808
GOOGOL = 10**100
last = 1


def fact(n: int) -> int:
    result = 1
    for i in range(2, n + 1):
        result *= i
    return result


def fib(n: int) -> int:
    a = 0
    b = 1
    for _ in range(n):
        c = a + b
        a = b
        b = c
    return a


def steps(n: int, count: int) -> int:
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        count += 1
    return count


def nested(rounds: int, step: int) -> int:
    total = 0
    while rounds > 0:
        inner = rounds
        while inner > 0:
            inner -= 2
            total += step
        rounds -= 1
    return total


def deep(n: int, x: int, half: float, up: bool) -> int:
    """Many values are alive on the way, and calls go through both versions."""
    if n == 0:
        return x
    inner = deep(n - 1, x * 3 if up else x, half / 2, not up)
    return inner + 1 if half < 0.5 else inner - n


def hash_of(seed: int, rounds: int) -> int:
    value = 14695981039346656037
    for i in range(rounds):
        value = ((value ^ (seed + i) & 255) * 1099511628211) & 0xFFFFFFFFFFFFFFFF
    return value


def gcd(a: int, b: int) -> int:
    while b:
        rest = a % b
        a = b
        b = rest
    return a


def power(base: int, exponent: int, modulus: int) -> int:
    result = 1
    while exponent:
        if exponent & 1:
            result = result * base % modulus
        base = base * base % modulus
        exponent >>= 1
    return result


def same(x: int) -> int:
    return x


def last_times(x: int) -> int:
    return last * x


def is_large(x: int) -> bool:
    return x > TOP or x < BOTTOM


print(fact(20), fact(21), fact(25), fact(100))
print(fib(92), fib(93), fib(94), fib(300))
print(steps(27, 0), steps(27, TOP - 111), steps(27, TOP - 110), steps(2**70 + 1, 0))
print(nested(50, -(10**15)), nested(100, 2**52))
print(deep(30, 1, 1.0, True), deep(90, 7, 1e30, True), deep(3, GOOGOL, 1.0, False))
print(hash_of(1, 1), hash_of(7, 1000))
print(gcd(fact(30), fib(120)), power(3, 10**20, 2**89 - 1))
for _ in range(6):
    last = last * 1000 + 7
print(last, last_times(1), last_times(-1000))
for _ in range(6):
    last = last * 1000 + 7
print(last, last // 1000**6, last % 1000**6, last_times(3))
last = BOTTOM
print(last, last - 1, same(last), same(last * 2), -last, last_times(1), last_times(-1))

print(TOP, TOP + 1, BOTTOM - 1, TOP * TOP, BOTTOM * BOTTOM, BOTTOM // -1, abs(BOTTOM), -BOTTOM)
print(BOTTOM % -1, GOOGOL % -7, -GOOGOL // 3, -GOOGOL % 3, GOOGOL // -(10**99), 7 // GOOGOL, -7 // GOOGOL)
print(1 << 63, 1 << 200, -1 << 64, GOOGOL >> 300, -GOOGOL >> 300, -GOOGOL >> 400, GOOGOL >> GOOGOL, 5 >> GOOGOL)
print(GOOGOL & 0xFFFF, -GOOGOL & 0xFFFF, GOOGOL | 1, GOOGOL ^ GOOGOL, -GOOGOL ^ 1, ~GOOGOL, -(2**64) | 2**64)
print(3**40, 3**41, (-3) ** 41, 2**63, 2**64, (-2) ** 63, (-1) ** GOOGOL, 0**GOOGOL, (-7) ** 0)
print(0xFFFF_FFFF_FFFF_FFFF, 0o7777777777777777777777, 0b1 + 18446744073709551615)
print(GOOGOL == GOOGOL + 1, GOOGOL < GOOGOL + 1, GOOGOL == 1e100, GOOGOL < 1e100, 2**100 == 2.0**100)
print(TOP == 9223372036854775807.0, TOP < 9223372036854775807.0, GOOGOL < 1e400, -GOOGOL > -1e400)
print(GOOGOL / 3, GOOGOL / 10**99, 1 / GOOGOL, TOP / 3, 10**400 / 10**399, 10 / 10**400, -GOOGOL / 2**330)
print(float(2**63), float(2**64 + 2**11), float(2**64 + 2**11 + 1), float(-(10**22)), GOOGOL * 0.5)
print(int(1e19), int(-1e30), round(1e23), round(-2.5), int(9.3e18), int(1.7976931348623157e308) % 1000007)
print((-(2**63) - 1) // 2 + 1, ((-(2**63) - 1) // 2 + 1) // -1, -(-(2**62)), 2**62, (-(2**62) - 1) // 1, 2**61 * 2 - 1)
print(max(GOOGOL, 3), min(-GOOGOL, 3), max(TOP, TOP + 1), bool(GOOGOL), GOOGOL and 1, 0 or GOOGOL)
print(is_large(TOP), is_large(TOP + 1), is_large(BOTTOM), is_large(BOTTOM - 1), GOOGOL if last else 1)
for i in range(TOP - 2, TOP + 3):
    print(i, end=" ")
for i in range(TOP + 5, TOP - 5, -4):
    print(i, end=" ")
for i in range(GOOGOL, 3 * GOOGOL + 1, GOOGOL):
    print(i % 1009, end=" ")
for i in range(TOP, GOOGOL):
    if i == TOP + 2:
        print("stop")
        break
total = 0
for i in range(100000):
    total += i * 200000000000000
print(total)


# The lowest number that fits in 64 bits, from the wide version of a function.
def lowest(x: int, y: int) -> int:
    z = x * y
    if z > 5:
        return -9223372036854775808
    return z


print(lowest(2**40, 2**40), lowest(2, 2))
