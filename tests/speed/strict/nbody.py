"""Planets that attract each other: arithmetic with attributes of objects."""

from __future__ import annotations

from math import sqrt


class Body:
    def __init__(self, x: float, y: float, z: float, vx: float, vy: float, vz: float, mass: float) -> None:
        self.x = x
        self.y = y
        self.z = z
        self.vx = vx
        self.vy = vy
        self.vz = vz
        self.mass = mass


def advance(bodies: list[Body], dt: float) -> None:
    for i in range(len(bodies)):
        a = bodies[i]
        for j in range(i + 1, len(bodies)):
            b = bodies[j]
            dx = a.x - b.x
            dy = a.y - b.y
            dz = a.z - b.z
            square = dx * dx + dy * dy + dz * dz
            assert square >= 1e-100
            pull = dt / (square * sqrt(square))
            a.vx -= dx * b.mass * pull
            a.vy -= dy * b.mass * pull
            a.vz -= dz * b.mass * pull
            b.vx += dx * a.mass * pull
            b.vy += dy * a.mass * pull
            b.vz += dz * a.mass * pull
    for body in bodies:
        body.x += dt * body.vx
        body.y += dt * body.vy
        body.z += dt * body.vz


def energy(bodies: list[Body]) -> float:
    total = 0.0
    for i in range(len(bodies)):
        a = bodies[i]
        total += 0.5 * a.mass * (a.vx * a.vx + a.vy * a.vy + a.vz * a.vz)
        for j in range(i + 1, len(bodies)):
            b = bodies[j]
            dx = a.x - b.x
            dy = a.y - b.y
            dz = a.z - b.z
            far = sqrt(dx * dx + dy * dy + dz * dz)
            assert far > 0.0
            total -= a.mass * b.mass / far
    return total


bodies = [
    Body(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 39.47841760435743),
    Body(
        4.84143144246472,
        -1.16032004402743,
        -0.103622044471123,
        0.606326392995832,
        2.81198684491626,
        -0.0252183616598876,
        0.0376936749387063,
    ),
    Body(
        8.34336671824458,
        4.1247985641243,
        -0.403523417114321,
        -1.01077434617879,
        1.82566237123041,
        0.00841576137658415,
        0.0112863261319688,
    ),
    Body(
        12.8943695621391,
        -15.1111514016986,
        -0.223307578892656,
        1.08279100644154,
        0.868713018169608,
        -0.0108326374013636,
        0.00172372405705971,
    ),
    Body(
        15.379697114851,
        -25.919314609988,
        0.179258772950371,
        0.979090732243898,
        0.594698998647676,
        -0.0347559555040781,
        0.00203368686992463,
    ),
]
print(energy(bodies))
for _ in range(500_000):
    advance(bodies, 0.01)
print(energy(bodies))
