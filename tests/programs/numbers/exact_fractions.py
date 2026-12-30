"""`Fraction` with whole numbers, floats and other fractions."""

import math
import random
from fractions import Fraction as F

print(
    F(6, -4), F(3), F(), repr(F("3/4")), F("-0.125"), F("1e3"), F(" 1_000/3 "), F(0.1), F(2.5), F("1.5e-2"), F(F(1, 2))
)
random.seed(9)
numbers = [F(random.randrange(-20, 20), random.randrange(1, 13)) for _ in range(12)]
for a in numbers:
    for b in numbers[:6]:
        print(a + b, a - b, a * b, a < b, a <= b, a == b, a > b, a >= b, max(a, b))
        if b:
            print(a / b, a // b, a % b)
    print(a + 2, 2 + a, a - 3, 3 - a, a * 4, 4 * a, a / 5, a // 2, a % 3, a**2, a**0, -a, +a, abs(a), bool(a))
    print(a + 0.5, 0.5 - a, a * 1.5, a / 0.3, a < 1, a > 0.5, a == 0.25, a == 2, 1 < a, 2 == a, 0.5 >= a)
    print(int(a), float(a), round(a), math.floor(a), math.ceil(a), math.trunc(a), hash(a), a.numerator, a.denominator)
    print(round(a, 1), a.limit_denominator(5), a.as_integer_ratio(), a.is_integer(), f"{a}", a**0.5 if a > 0 else 0.0)
    if a:
        print(5 / a, a**-2, 7 // a, 9 % a)
print(sum(numbers), sum([F(1, 3)] * 3) == 1, sorted(numbers)[:4], {F(1, 2): "half"}[F(2, 4)], len(set(numbers)))
print(math.pi, F(math.pi), F(math.pi).limit_denominator(1000))
total = F(0)
for i in range(1, 20):
    total += F(1, i)
print(total)
for wrong in (
    "1/0", "abc", "1/", "/2", "1.5/2", "", "1__0", ".", "+", "- 1", "1 /2", "1/ 2", "2.", ".5",
    "1e", "1e5e", "1_0.2_5E+1_0",
):
    try:
        print(wrong, F(wrong))
    except (ValueError, ZeroDivisionError) as e:
        print(type(e).__name__, e)
zero = numbers[0] - numbers[0]
for step in range(6):
    try:
        if step == 0:
            print(numbers[1] / zero)
        elif step == 1:
            print(numbers[1] // zero)
        elif step == 2:
            print(numbers[1] % 0)
        elif step == 3:
            print(3 / zero)
        elif step == 4:
            print(zero**-1)
        else:
            print(F(3, 0))
    except ZeroDivisionError as e:
        print(e)
