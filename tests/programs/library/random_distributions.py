"""The numbers of `random` for a gamma, beta, binomial or circular distribution."""
import random
import sys

random.seed(7)
one = len(sys.argv)
for a, b in [(0.5, 1.0), (1.0, 2.0), (2.5, 0.5), (9.0, 3), (0.01, 1.0), (1.0001, 1e-3)]:
    print([random.gammavariate(a, b) for _ in range(4)])
    print([random.betavariate(a, b) for _ in range(3)], [random.vonmisesvariate(a, b) for _ in range(3)])
print(random.vonmisesvariate(1.0, 0.0), random.vonmisesvariate(-3, 1e-7))
print([random.binomialvariate() for _ in range(9)], [random.binomialvariate(10, 0.3) for _ in range(9)])
print([random.binomialvariate(1000, 0.7) for _ in range(9)], [random.binomialvariate(100, 0.25) for _ in range(9)])
print(random.binomialvariate(n=5, p=0.0), random.binomialvariate(5, 1.0), random.binomialvariate(10**12, 0.4))
print(random.binomialvariate(0, 0.4), random.binomialvariate(10, 1e-300))
print(sum(random.binomialvariate(60, 0.4) for _ in range(5000)), sum(random.gammavariate(3, 1) for _ in range(5000)))


def wrong(kind: str) -> float:
    if kind == "gamma":
        return random.gammavariate(one - 1, 1)
    return float(random.binomialvariate(3 - 4 * one if kind == "count" else 3, 1.5))


for kind in ("gamma", "count", "chance"):
    try:
        print(wrong(kind))
    except ValueError as error:
        print(kind, error)
