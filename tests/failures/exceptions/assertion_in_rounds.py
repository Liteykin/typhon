"""An `assert` about floats in a loop that writes. It doesn't hold for something that isn't a number."""

from dataclasses import dataclass


@dataclass
class Body:
    x: float
    mass: float
    speed: float = 0.0


def push(bodies: list[Body], sizes: list[float], time: float) -> None:
    for i in range(len(bodies)):
        a = bodies[i]
        for b in bodies:
            square = (a.x - b.x) * (a.x - b.x) + 0.5
            assert square >= 0.5, "too close"
            a.speed += b.mass * time / square
        a.x += a.speed


bodies = [Body(1.0, 1.0), Body(3.0, 2.0)]
sizes = [0.0, 0.0]
push(bodies, sizes, 0.5)
print(bodies)
bodies[1].x = float("nan")
push(bodies, sizes, 0.5)
print(bodies)
