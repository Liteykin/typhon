"""Mean, median, deviation, correlation and other numbers about a list."""

import math


def mean(values):
    return sum(values) / len(values)


def median(values):
    ordered = sorted(values)
    middle = len(ordered) // 2
    if len(ordered) % 2:
        return ordered[middle]
    return (ordered[middle - 1] + ordered[middle]) / 2


def deviation(values, sample=True):
    m = mean(values)
    n = len(values) - 1 if sample else len(values)
    return math.sqrt(sum((v - m) ** 2 for v in values) / n)


def mode(values):
    counts = {}
    for v in values:
        counts[v] = counts.get(v, 0) + 1
    most = max(counts.values())
    return [v for v, n in counts.items() if n == most]


def correlation(xs, ys):
    mx, my = mean(xs), mean(ys)
    top = sum((x - mx) * (y - my) for x, y in zip(xs, ys))
    return top / math.sqrt(sum((x - mx) ** 2 for x in xs) * sum((y - my) ** 2 for y in ys))


def percentile(values, p):
    ordered = sorted(values)
    position = (len(ordered) - 1) * p / 100
    low = int(position)
    high = min(low + 1, len(ordered) - 1)
    part = position - low
    return ordered[low] * (1 - part) + ordered[high] * part


def normalize(values):
    low, high = min(values), max(values)
    if high == low:
        return [0.0] * len(values)
    return [(v - low) / (high - low) for v in values]


def summary(name, values):
    functions = {"mean": mean, "median": median, "stdev": deviation}
    parts = [f"{label}={function(values):.3f}" for label, function in functions.items()]
    print(name, *parts)


heights = [1.62, 1.75, 1.8, 1.68, 1.91, 1.75]
weights = [55.5, 71.0, 82.3, 64.0, 95.2, 70.1]
summary("heights", heights)
summary("weights", weights)
print(mode(heights), round(correlation(heights, weights), 4), percentile(weights, 90))
print([round(v, 2) for v in normalize(heights)], deviation(weights, False))
