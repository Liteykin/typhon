"""`NormalDist`, `median_grouped`, and densities that are estimated with every kernel."""
from statistics import NormalDist, StatisticsError, kde, kde_random, median_grouped

for data in ([1, 2, 2, 3, 4, 4, 4, 4, 4, 5], [52, 52, 53, 54], [1]):
    print(median_grouped(data), median_grouped(data, 5), median_grouped([x / 2 for x in data], interval=0.5))

a = NormalDist(100, 15)
b = NormalDist(mu=90.5, sigma=12)
print(a, b, NormalDist(), a.mean, a.median, a.mode, a.stdev, a.variance)
print(a + b, a - b, a + 5, 5 + a, a - 5, 5 - a, a * 2, -2 * a, a / 3, -a, +a, a == NormalDist(100, 15), a == b)
print([a.pdf(x) for x in (80, 100, 131.5)], [a.cdf(x) for x in (80, 100, 131.5)], a.zscore(130))
print([a.inv_cdf(p) for p in (1e-15, 0.001, 0.2, 0.5, 0.77, 0.99, 1 - 1e-13)], a.quantiles(), a.quantiles(10)[2:5])
print(a.overlap(b), b.overlap(a), a.overlap(a + 3), hash(a) == hash(NormalDist(100, 15)))
print(NormalDist.from_samples([1, 2, 4, 9]), NormalDist.from_samples([1.5, 2.25, 4.0]), a.samples(5, seed=7))

NAMES = ["normal", "gauss", "logistic", "sigmoid", "rectangular", "uniform", "triangular", "parabolic", "epanechnikov",
         "quartic", "biweight", "triweight", "cosine"]
sample = [-2.1, -1.3, -0.4, 1.9, 5.1, 6.2]
for name in NAMES:
    f, c = kde(sample, 1.5, name), kde([1, 2, 5], 0.75, name, cumulative=True)
    pick = kde_random(sample, 1.5, name, seed=8675309)
    print(name, [f(x) for x in (-3.0, 0.1, 5.5)], [c(x) for x in (0.9, 2.5, 7.0)], [round(pick(), 9) for _ in range(6)])
print(kde_random([1, 2, 3], 0.5, seed=1)())

tries = [
    lambda: NormalDist(0, -1).mean, lambda: NormalDist(0, 0).pdf(1), lambda: NormalDist(0, 0).cdf(1),
    lambda: NormalDist().inv_cdf(1.0), lambda: NormalDist(0, 0).overlap(a), lambda: NormalDist(0, 0).zscore(3),
    lambda: kde([1.5], 0.0)(1.0), lambda: kde([1.5], 1, "round")(1.0), lambda: kde(sample[:0], 1)(1.0),
    lambda: kde_random([1.5], -1.0)(), lambda: median_grouped(sample[:0]),
]
for attempt in tries:
    try:
        attempt()
    except StatisticsError as error:
        print(error)
