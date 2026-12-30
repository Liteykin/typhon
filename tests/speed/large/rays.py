"""Draws mirroring balls on a chequered floor, by following the light from the eye back to its source."""

import math
from abc import ABC, abstractmethod
from dataclasses import dataclass


@dataclass(slots=True)
class Vector:
    x: float
    y: float
    z: float

    def __add__(self, other: Vector) -> Vector:
        return Vector(self.x + other.x, self.y + other.y, self.z + other.z)

    def __sub__(self, other: Vector) -> Vector:
        return Vector(self.x - other.x, self.y - other.y, self.z - other.z)

    def __mul__(self, factor: float) -> Vector:
        return Vector(self.x * factor, self.y * factor, self.z * factor)

    def dot(self, other: Vector) -> float:
        return self.x * other.x + self.y * other.y + self.z * other.z

    def unit(self) -> Vector:
        return self * (1.0 / math.sqrt(self.dot(self)))

    def mirrored(self, normal: Vector) -> Vector:
        return self - normal * (2.0 * self.dot(normal))


@dataclass(slots=True)
class Ray:
    origin: Vector
    direction: Vector

    def at(self, distance: float) -> Vector:
        return self.origin + self.direction * distance


class Shape(ABC):
    def __init__(self, mirror: float) -> None:
        self.mirror = mirror

    @abstractmethod
    def distance(self, ray: Ray) -> float | None:
        """How far a ray goes until it hits the shape."""

    @abstractmethod
    def normal(self, point: Vector) -> Vector: ...

    @abstractmethod
    def color(self, point: Vector) -> Vector: ...


class Ball(Shape):
    def __init__(self, center: Vector, radius: float, color: Vector, mirror: float) -> None:
        super().__init__(mirror)
        self.center = center
        self.radius = radius
        self.paint = color

    def distance(self, ray: Ray) -> float | None:
        offset = ray.origin - self.center
        half = offset.dot(ray.direction)
        rest = half * half - offset.dot(offset) + self.radius * self.radius
        if rest < 0.0:
            return None
        root = math.sqrt(rest)
        for distance in (-half - root, -half + root):
            if distance > 0.0001:
                return distance
        return None

    def normal(self, point: Vector) -> Vector:
        return (point - self.center) * (1.0 / self.radius)

    def color(self, point: Vector) -> Vector:
        return self.paint


class Floor(Shape):
    def __init__(self, height: float, light: Vector, dark: Vector, mirror: float) -> None:
        super().__init__(mirror)
        self.height = height
        self.light = light
        self.dark = dark

    def distance(self, ray: Ray) -> float | None:
        if ray.direction.y > -0.0001:
            return None
        distance = (self.height - ray.origin.y) / ray.direction.y
        return distance if distance > 0.0001 else None

    def normal(self, point: Vector) -> Vector:
        return Vector(0.0, 1.0, 0.0)

    def color(self, point: Vector) -> Vector:
        return self.light if (math.floor(point.x) + math.floor(point.z)) % 2 == 0 else self.dark


class Scene:
    def __init__(self, shapes: list[Shape], lamp: Vector) -> None:
        self.shapes = shapes
        self.lamp = lamp
        self.rays = 0

    def nearest(self, ray: Ray) -> tuple[Shape, float] | None:
        self.rays += 1
        best: tuple[Shape, float] | None = None
        for shape in self.shapes:
            distance = shape.distance(ray)
            if distance is not None and (best is None or distance < best[1]):
                best = shape, distance
        return best

    def color(self, ray: Ray, bounces: int) -> Vector:
        """The light that comes back along a ray."""
        hit = self.nearest(ray)
        if hit is None:
            return Vector(0.1, 0.2, 0.4) * (1.0 - max(ray.direction.y, 0.0))
        shape, distance = hit
        point = ray.at(distance)
        normal = shape.normal(point)
        to_lamp = self.lamp - point
        lamp = Ray(point, to_lamp.unit())
        brightness = 0.15
        gloss = 0.0
        blocker = self.nearest(lamp)
        if blocker is None or blocker[1] ** 2 > to_lamp.dot(to_lamp):
            brightness += 0.85 * max(normal.dot(lamp.direction), 0.0)
            gloss = max(lamp.direction.mirrored(normal).dot(ray.direction), 0.0) ** 40.0
        result = shape.color(point) * brightness + Vector(gloss, gloss, gloss)
        if bounces > 0 and shape.mirror > 0.0:
            reflected = self.color(Ray(point, ray.direction.mirrored(normal)), bounces - 1)
            result = result * (1.0 - shape.mirror) + reflected * shape.mirror
        return result


def level(value: float) -> int:
    return int(min(value, 1.0) * 255.0)


def main() -> None:
    shapes: list[Shape] = [Floor(-1.0, Vector(0.9, 0.9, 0.85), Vector(0.2, 0.25, 0.3), 0.2)]
    for i in range(7):
        angle = i * math.tau / 7.0
        center = Vector(2.2 * math.cos(angle), -0.4 + 0.1 * i, 6.0 + 2.2 * math.sin(angle))
        shapes.append(Ball(center, 0.6, Vector(0.3 + 0.1 * i, 0.9 - 0.1 * i, 0.5), 0.3))
    shapes.append(Ball(Vector(0.0, 0.3, 6.0), 1.2, Vector(0.9, 0.9, 0.9), 0.7))
    scene = Scene(shapes, Vector(-6.0, 9.0, -2.0))
    width, height = 630, 360
    eye = Vector(0.0, 1.0, -1.0)
    checksum = 0
    for row in range(height):
        line = ""
        for column in range(width):
            x = (column + 0.5 - width / 2) / height
            y = (height / 2 - row - 0.5) / height
            color = scene.color(Ray(eye, Vector(x, y - 0.1, 1.0).unit()), 3)
            red, green, blue = level(color.x), level(color.y), level(color.z)
            checksum = (checksum * 31 + red * 65_536 + green * 256 + blue) % 1_000_000_007
            if column % 9 == 4:
                line += " .:-=+*#%@"[(red + green + blue) * 10 // 766]
        if row % 18 == 9:
            print(line.rstrip())
    print(f"{width} x {height} points, {scene.rays} rays, checksum {checksum}")


main()
