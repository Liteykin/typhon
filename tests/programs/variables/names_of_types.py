"""Types with names of their own that are used above the place where they are set, and `NewType`."""

from __future__ import annotations

from typing import NewType


class Scene:
    def __init__(self, shapes: list[Shape], names: Names) -> None:
        self.shapes = shapes
        self.names = names

    def find(self, name: str) -> Found:
        at = self.names.get(name)
        return self.shapes[at] if at is not None else None


class Shape:
    def __init__(self, size: Size) -> None:
        self.size = size


Size = float
Names = dict[str, int]
type Found = Shape | None

xs = list[int]()
xs.append(3)
ys = dict[str, list[int]]()
ys["a"] = xs
zs = set[tuple[int, int]]()
zs.add((1, 2))
print(xs, ys, zs, list[str]("abc"), Size("2.5"))
scene = Scene([Shape(1.5), Shape(2.5)], {"a": 1})
found = scene.find("a")
print(found.size if found else None, scene.find("b") is None)


def local() -> int:
    seen = set[int]()
    seen.add(1)
    seen.add(1)
    return len(seen)


print(local())

UserId = NewType("UserId", int)
Email = NewType("Email", str)


def greet(user: UserId, email: Email) -> str:
    return f"{user}: {email.lower()}"


users: dict[UserId, Email] = {UserId(1): Email("A@B")}
print(greet(UserId(5), Email("X")), users[UserId(1)], UserId(2) + 1)
