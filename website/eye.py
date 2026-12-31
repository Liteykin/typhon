"""Draws the eye of a storm with a single line, thick where the picture is dark."""

from math import acosh, asin, atan2, cos, hypot, log, pi, sin
from random import Random

TURNS = 64  # of the line around the middle
STEPS = 160  # in each turn
IRIS = 0.45  # how far it reaches, if the whole picture reaches 1
SLIT = 0.33  # how far the pupil reaches up and down

random = Random(14)
GRAIN = [[random.random() for _ in range(256)] for _ in range(64)]


def smooth(start: float, end: float, x: float) -> float:
    """Goes from 0 at the start to 1 at the end, without a corner."""
    t = min(max((x - start) / (end - start), 0.0), 1.0)
    return t * t * (3.0 - 2.0 * t)


def noise(turn: float, count: int, depth: float) -> float:
    """A soft pattern with `count` random values around a circle."""
    x, y = turn % 1.0 * count, depth % 64.0
    column, row = int(x), int(y)
    right, down = smooth(0.0, 1.0, x - column), smooth(0.0, 1.0, y - row)
    near, far = GRAIN[row % 64], GRAIN[(row + 1) % 64]
    here, next = column % count, (column + 1) % count
    above = near[here] + (near[next] - near[here]) * right
    below = far[here] + (far[next] - far[here]) * right
    return above + (below - above) * down


def iris(x: float, y: float) -> float:
    """Fine fibers that leave the pupil at right angles and lose themselves in the dark."""
    up, down = hypot(x, y - SLIT), hypot(x, y + SLIT)
    turn = asin(min(max((down - up) / (2.0 * SLIT), -1.0), 1.0)) / (2.0 * pi)
    away = acosh(max((up + down) / (2.0 * SLIT), 1.0))
    turn = turn if x > 0.0 else 0.5 - turn
    turn += 0.012 * noise(turn, 19, 5.0 * away)
    fibers = 0.4 * noise(turn, 61, 14.0 * away) + 0.6 * noise(turn, 79, 6.0 * away + 9.0)
    far = hypot(x, y) / IRIS
    shape = 0.97 - 0.62 * smooth(0.25, 0.95, far)
    return shape * (0.5 + 0.68 * smooth(0.25, 0.75, fibers)) * smooth(1.0, 0.72, far)


def storm(turn: float, far: float) -> float:
    """Clouds in two arms that wind around the eye, and calm air outside."""
    turn += 0.7 * log(far)
    wind = noise(turn, 5, 6.0 * far)
    clouds = 0.42 * wind + 0.3 * noise(turn + 0.12 * wind, 17, 14.0 * far)
    clouds += 0.28 * noise(turn + 0.06 * wind, 61, 30.0 * far)
    arms = 0.5 + 0.5 * cos(2.0 * pi * (2.0 * turn - 0.5 * log(far) + 1.1 * clouds))
    bright = smooth(0.18, 0.92, 0.46 * arms + 0.7 * clouds)
    calm = smooth(0.7, 0.98, far)
    return smooth(0.98, 1.5, far / IRIS) * (bright + (1.0 - bright) * calm)


def light(x: float, y: float) -> float:
    """How bright the picture is at a point, from 0 to 1."""
    across, along = 0.8 * x + 0.6 * y + 0.23, 0.6 * x - 0.8 * y - 0.05
    if hypot(across / 0.042, along / 0.085) < 1.0:
        return 1.0  # a window that the eye reflects
    if abs(x) < 0.046 * (1.0 - (y / SLIT) ** 2):
        return 0.0  # the pupil
    far, turn = max(hypot(x, y), 0.001), atan2(y, x) / (2.0 * pi)
    return iris(x, y) if far < IRIS else storm(turn, far)


def width(step: int) -> float:
    """How much of its place the line fills here, by the mean of 121 points."""
    total = 0.0
    for i in range(-5, 6):
        for j in range(-5, 6):
            angle = pi - 2.0 * pi * (step + i / 11) / STEPS
            far = (step / STEPS + j / 11) / TURNS
            total += light(far * cos(angle), far * sin(angle))
    return 0.94 - 0.82 * total / 121


def edge(side: float) -> list[tuple[int, int]]:
    points: list[tuple[int, int]] = []
    for step, width in enumerate(WIDTHS):
        angle = pi - 2.0 * pi * step / STEPS
        far = 1000.0 * (step / STEPS + side * width / 2.0) / TURNS
        points.append((round(far * cos(angle)), round(far * sin(angle))))
    return points


WIDTHS = [width(step) for step in range(TURNS * STEPS + 1)]
line = edge(1.0) + edge(-1.0)[::-1]
moves = "".join(f"l{x - a} {y - b}" for (a, b), (x, y) in zip(line, line[1:]))
print('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1000 -1000 2000 2000">')
print(f'<path d="M{line[0][0]} {line[0][1]}{moves.replace(" -", "-")}z"/></svg>')
