"""Data classes with vectors in them, made anew in each step."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class Vector:
    x: float
    y: float

    def add(self, other: Vector) -> Vector:
        return Vector(self.x + other.x, self.y + other.y)

    def scale(self, k: float) -> Vector:
        return Vector(self.x * k, self.y * k)


@dataclass
class Particle:
    place: Vector
    speed: Vector


def step(particles: list[Particle], dt: float) -> None:
    for p in particles:
        p.place = p.place.add(p.speed.scale(dt))
        if p.place.x > 100.0:
            p.speed = p.speed.scale(-1.0)


def run(count: int, rounds: int) -> float:
    particles = [Particle(Vector(float(i % 90), 0.0), Vector(float(i % 7), 1.0)) for i in range(count)]
    for _ in range(rounds):
        step(particles, 0.01)
    total = 0.0
    for p in particles:
        total += p.place.x + p.place.y
    return total


print(run(1_000, 3_000))
