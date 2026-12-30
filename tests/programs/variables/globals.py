"""Module variables that functions read."""

LIMIT = 3
RATE = 0.5
debug = False
counter = 0


def scaled(n: int) -> float:
    if debug:
        print("scaled", n, counter)
    return n * RATE * LIMIT


def outer(n: int) -> float:
    return scaled(n) + later


later = 100.0
print(outer(2))
debug = True
for counter in range(3):
    print(outer(counter))
RATE = RATE * 2
print(outer(2), counter)
