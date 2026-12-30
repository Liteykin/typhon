"""Powers modulo a prime number, by squaring."""


def power(base: int, exponent: int, modulus: int) -> int:
    assert 1 <= modulus <= 2_000_000_000
    result = 1
    base %= modulus
    while exponent > 0:
        if exponent % 2 == 1:
            result = result * base % modulus
        base = base * base % modulus
        exponent //= 2
    return result


def total(limit: int) -> int:
    result = 0
    for n in range(limit):
        result ^= power(n, 1_000_000_005, 1_000_000_007)
    return result


print(total(150_000))
