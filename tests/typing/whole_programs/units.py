"""Turns lengths, weights and temperatures into other units."""

import math

FACTORS = {
    "length": {"m": 1.0, "km": 1000.0, "cm": 0.01, "mile": 1609.344},
    "weight": {"kg": 1.0, "g": 0.001, "lb": 0.45359237},
}


def find_kind(unit):
    for kind, units in FACTORS.items():
        if unit in units:
            return kind
    raise KeyError(unit)


def convert(value, source, target):
    if source in ("C", "F") and target in ("C", "F"):
        return convert_temperature(value, source, target)
    kind = find_kind(source)
    if find_kind(target) != kind:
        raise ValueError(f"can't convert {source} to {target}")
    units = FACTORS[kind]
    return value * units[source] / units[target]


def convert_temperature(value, source, target):
    if source == target:
        return value
    return value * 9 / 5 + 32 if source == "C" else (value - 32) * 5 / 9


def rounded(value, digits=3):
    if value == 0:
        return 0.0
    size = len(str(int(abs(value))))
    return round(value, max(digits - size, 0))


def parse(text):
    words = text.split()
    return float(words[0]), words[1], words[3]


def ask(questions):
    for question in questions:
        try:
            value, source, target = parse(question)
            print(f"{question} = {rounded(convert(value, source, target))}")
        except (KeyError, ValueError) as e:
            print(f"{question}: {type(e).__name__}: {e}")


def distance(a, b):
    return math.sqrt(sum((p - q) ** 2 for p, q in zip(a, b)))


ask(["10 mile in km", "3 kg in lb", "100 C in F", "5 m in kg", "1 foot in m", "0 km in m"])
print(distance((0, 0), (3, 4)), distance([1.5], [0.5]))
