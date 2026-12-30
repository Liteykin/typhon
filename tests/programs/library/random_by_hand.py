"""`random` where the first numbers are 0, what it refuses, and `SystemRandom`, which has no state."""

import random
from collections.abc import Callable


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (ValueError, IndexError, NotImplementedError, TypeError, OverflowError, ZeroDivisionError) as error:
        return f"{type(error).__name__}: {error}"


def starting_with(zeros: int) -> random.Random:
    """A generator whose state makes its first numbers 0. Each of them takes two words."""
    made = random.Random(12)
    version, words, following = made.getstate()
    made.setstate((version, (0,) * (2 * zeros) + words[2 * zeros : 624] + (0,), following))
    return made


print("== numbers that have to be drawn again")
for zeros in range(4):
    some = starting_with(zeros)
    print([f"{some.gammavariate(alpha, 1.5):.12g}" for alpha in (2.5, 1.0, 0.5)], [f"{starting_with(zeros).gammavariate(alpha, 1.5):.12g}" for alpha in (1.0, 0.5)])
    print(starting_with(zeros).binomialvariate(10, 0.3), starting_with(zeros).binomialvariate(200, 0.4), starting_with(zeros).binomialvariate(200, 0.7), starting_with(zeros).binomialvariate())
    print(f"{starting_with(zeros).betavariate(1.0, 1.0):.12g} {starting_with(zeros).vonmisesvariate(1.0, 4.0):.12g} {starting_with(zeros).vonmisesvariate(1.0, 0.0):.12g} {starting_with(zeros).gauss(1.0, 2.0):.12g}")
    print(f"{starting_with(zeros).triangular(1.0, 5.0):.12g} {starting_with(zeros).triangular(1.0, 5.0, 2.0):.12g} {starting_with(zeros).expovariate(2.0):.12g} {starting_with(zeros).paretovariate(3.0):.12g} {starting_with(zeros).weibullvariate(1.0, 2.0):.12g}")
    print(starting_with(zeros).random(), starting_with(zeros).getrandbits(33), starting_with(zeros).randrange(100), starting_with(zeros).choice("abc"), starting_with(zeros).sample(range(20), 4))

print("== what isn't possible")
plain = random.Random(3)
print(said(lambda: plain.gammavariate(0.0, 1.0)), said(lambda: plain.binomialvariate(-1)), said(lambda: plain.binomialvariate(3, 1.5)), plain.binomialvariate(3, 0.0), plain.binomialvariate(3, 1.0), said(lambda: plain.expovariate(0.0)))
print(said(lambda: plain.randrange(3, 3)), said(lambda: plain.randrange(0)), said(lambda: plain.randrange(1, 5, 0)), said(lambda: plain.choice([1][:0])), said(lambda: plain.sample([1, 2], 3)), said(lambda: plain.sample([1, 2], -1)))
print(said(lambda: plain.choices([1, 2], [1])), said(lambda: plain.choices([1, 2], [0, 0])), said(lambda: plain.choices([1, 2], cum_weights=[1])), plain.getrandbits(0), plain.randbytes(0))
for below in (-1, -20):
    print(said(lambda: plain.getrandbits(below)), said(lambda: plain.randbytes(below)))
system = random.SystemRandom()
print(said(system.getstate), said(lambda: system.setstate(plain.getstate())), 0 <= system.random() < 1, system.randrange(5) in range(5), len(system.randbytes(5)), system.getrandbits(70) < 1 << 70, system.choice("a"), sorted(system.sample([1, 2, 3], 3)))
system.seed(3)
random.seed(5)
state = random.getstate()
first_numbers = (random.random(), random.randint(1, 6), random.gauss(), random.getrandbits(40))
random.setstate(state)
print(first_numbers == (random.random(), random.randint(1, 6), random.gauss(), random.getrandbits(40)), random.randbytes(3), random.randrange(10, 0, -3))
