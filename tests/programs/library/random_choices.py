"""What `random` picks out of a list, and in which order."""

import random
from random import choice, sample

random.seed(11)
xs = ["a", "b", "c", "d"]
print(random.choice(xs), choice([1, 2, 3]), choice((4, 5, 6)), choice([1.5]), choice([(1, "x"), (2, "y")]))
random.shuffle(xs)
print(xs)
ys = list(range(30))
random.shuffle(ys)
print(ys, sample(ys, 5), sample(xs, 2), sample(ys, 0), sample(ys, 30))
print(
    random.choices(xs, k=6),
    random.choices([1, 2, 3], [1, 0, 5], k=8),
    random.choices([1, 2, 3], weights=[0.5, 0.25, 0.25], k=3),
    random.choices(xs, cum_weights=[1, 2, 3, 10], k=5),
    random.choices(xs),
)
print(random.sample(["r", "g"], counts=[3, 2], k=4))
r = random.Random(5)
print(r.choice(xs), r.sample(ys, 3), r.choices(ys, k=2))
r.shuffle(xs)
print(xs)


def attempt(what: int) -> None:
    none: list[int] = []
    try:
        if what == 0:
            print(random.choice(none))
        elif what == 1:
            print(random.choices(none, k=0), random.choices(none))
        elif what == 2:
            print(random.choices([1, 2], [1, -1]))
        elif what == 3:
            print(random.choices([1, 2], [1.0, float("inf")]))
        elif what == 4:
            print(random.choices([1, 2], [1]))
        elif what == 5:
            print(random.sample([1, 2], 3))
        elif what == 6:
            print(random.sample([1, 2], -1))
        elif what == 7:
            print(random.sample([1, 2], 1, counts=[1]))
        elif what == 8:
            print(random.sample([1], 1, counts=[-1]))
        elif what == 9:
            print(random.sample([1, 2, 3], 7, counts=[4, 0, 4]), random.sample(none, 0), random.choices([1], k=-1))
        elif what == 10:
            print(random.choices([1, 2], [1, 1], cum_weights=[1, 2]))
        elif what == 11:
            random.shuffle(none)
            print(none, random.choices("abc", [0.1, 0.2, 0.3], k=4), random.choice("xyz"), random.sample("hello", 3))
    except (ValueError, TypeError, IndexError) as error:
        print(what, type(error).__name__, error)


for i in range(12):
    attempt(i)
for n in [5, 6, 21, 22, 60, 90, 100, 1000, 5000]:
    for k in [0, 1, 5, 6, 12, 20]:
        if k <= n:
            print(n, k, random.sample(list(range(n)), k), random.random())
