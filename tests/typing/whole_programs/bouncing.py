"""Balls that fall and bounce, with a class for vectors and its operators."""

import math


class Vector:
    def __init__(self, x=0.0, y=0.0):
        self.x = x
        self.y = y

    def __add__(self, other):
        return Vector(self.x + other.x, self.y + other.y)

    def __sub__(self, other):
        return Vector(self.x - other.x, self.y - other.y)

    def __mul__(self, factor):
        return Vector(self.x * factor, self.y * factor)

    def length(self):
        return math.sqrt(self.x**2 + self.y**2)

    def __repr__(self):
        return f"({self.x:.3f}, {self.y:.3f})"


GRAVITY = Vector(0, -9.81)


class Ball:
    count = 0

    def __init__(self, position, velocity, radius=0.5):
        self.position = position
        self.velocity = velocity
        self.radius = radius
        self.bounces = 0
        Ball.count += 1
        self.number = Ball.count

    def update(self, dt):
        self.velocity = self.velocity + GRAVITY * dt
        self.position = self.position + self.velocity * dt
        if self.position.y < self.radius:
            self.position.y = self.radius
            self.velocity.y = -self.velocity.y * 0.8
            self.bounces += 1

    def energy(self):
        v = self.velocity.length()
        return v * v / 2 - GRAVITY.y * self.position.y


class World:
    def __init__(self, *balls):
        self.balls = list(balls)
        self.time = 0

    def run(self, seconds, dt=0.01):
        while self.time < seconds:
            for ball in self.balls:
                ball.update(dt)
            self.time += dt

    def highest(self):
        return max((b.position.y for b in self.balls), default=0)


world = World(Ball(Vector(0, 10), Vector(1, 0)), Ball(Vector(5, 2), Vector(-1, 5), radius=1))
world.run(2)
for ball in world.balls:
    print(ball.number, ball.position, ball.velocity, ball.bounces, round(ball.energy(), 2))
print(f"{world.highest():.3f}")
