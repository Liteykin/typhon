"""The numbers of `random` for a seed, and what it refuses."""

import random
from random import Random, randint


def show(seed: int) -> None:
    random.seed(seed)
    print(
        seed,
        random.random(),
        random.random(),
        random.getrandbits(1),
        random.getrandbits(31),
        random.getrandbits(32),
        random.getrandbits(33),
    )
    print(random.getrandbits(64), random.getrandbits(0), random.getrandbits(100), random.getrandbits(200))
    print(
        random.randint(1, 6),
        randint(-5, 5),
        randint(3, 3),
        random.randrange(10),
        random.randrange(5, 50),
        random.randrange(0, 100, 7),
        random.randrange(100, 0, -9),
        random.randrange(-3, -1),
    )
    print(
        random.randint(0, 10**12), random.randint(-(10**18), 10**18), random.randint(0, 10**30), random.randrange(2**63)
    )
    print(random.uniform(1, 10), random.uniform(-0.5, 0.5), random.uniform(5, 5), random.uniform(10, 1))
    print(
        random.gauss(),
        random.gauss(0, 1),
        random.gauss(5.0, 2),
        random.gauss(mu=1, sigma=0.1),
        random.normalvariate(),
        random.normalvariate(10, 3),
    )
    print(
        random.triangular(),
        random.triangular(1, 5),
        random.triangular(1, 5, 2),
        random.triangular(0, 10, mode=9.5),
        random.triangular(high=3),
    )
    print(
        random.lognormvariate(0, 1),
        random.expovariate(),
        random.expovariate(3),
        random.paretovariate(2),
        random.weibullvariate(1, 1.5),
    )


for seed in [0, 1, 42, -42, 2**31, 2**32 - 1, 2**32, 2**32 + 1, 2**63 - 1]:
    show(seed)
show(123456789012345678901234567890)
show(-(3**2000))
show(7**4000)

rng = Random(7)
other = random.Random(7)
print(
    rng.random() == other.random(),
    rng.randint(1, 100),
    other.randint(1, 100),
    rng.gauss(0, 1),
    other.gauss(0, 1),
    rng.gauss(0, 1),
)
rng.seed(7)
print(rng.random(), rng.gauss(0, 1), other.gauss(0, 1))
total = 0.0
bits = 0
for _ in range(5000):
    total += rng.random()
    bits ^= rng.getrandbits(48)
    bits += rng.randrange(1000)
print(total, bits)
free = Random()
print(0.0 <= free.random() < 1.0, free.random() != Random().random())
random.seed()
print(random.random() != random.random())
random.seed(None)
xs = list(range(20))
random.seed(5)
print(xs[random.randrange(len(xs))], xs[randint(0, 19)])


def attempt(what: int) -> None:
    try:
        if what == 0:
            print(random.randrange(what))
        elif what == 1:
            print(random.randrange(5, what))
        elif what == 2:
            print(random.randrange(5, 9, what - 2))
        elif what == 3:
            print(random.randrange(5, 9, -what))
        elif what == 4:
            print(random.randint(what, 3))
        elif what == 5:
            print(random.getrandbits(-what))
        elif what == 6:
            print(random.randrange(what, step=2))
        elif what == 7:
            print(random.expovariate(what - 7))
        elif what == 8:
            print(random.paretovariate(what - 8))
        elif what == 9:
            print(random.triangular(9.0, 9.0), random.gauss(what, 0))
        elif what == 10:
            print(random.randrange(-3))
    except (ValueError, TypeError, ZeroDivisionError) as error:
        print(what, type(error).__name__, error)


for what in range(11):
    attempt(what)
