"""Helpers that nobody calls here. How they use their parameters says a lot, but not everything."""


def mix(a, b, t):
    return a * (1 - t) + b * t


def mean(values):
    return sum(values) / len(values)


def variance(xs):
    m = mean(xs)
    return sum((x - m) ** 2 for x in xs) / len(xs)


def gcd(a, b):
    while b:
        a, b = b, a % b
    return a


def is_prime(n):
    if n < 2:
        return False
    return all(n % d for d in range(2, int(n**0.5) + 1))


def ratio(part, whole):
    return part / whole if whole else 0.0


def dot(u, v):
    return sum(a * b for a, b in zip(u, v))


def transpose(rows):
    return [[row[i] for row in rows] for i in range(len(rows[0]))]


def flatten(nested):
    return [x for inner in nested for x in inner]


def add(a, b):
    return a + b


def numbered(rows):
    for i, row in enumerate(rows, 1):
        print(i, row.strip())


def table(d):
    for k, v in sorted(d.items()):
        print(k.upper(), v + 1)


def back(xs):
    return [x.title() for x in reversed(xs)]


def pairs(names, ages):
    for name, age in zip(names, ages):
        print(name.upper(), age + 1)


def fill():
    out = []
    for x in out:
        print(x.upper())
    return out


def up(pairs):
    return [k.upper() + str(v + 1) for k, v in pairs]


def up2(d):
    return {k.upper(): v + 1 for k, v in d.items()}


print("ready")
