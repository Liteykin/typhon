"""`__init__` without `-> None`."""

from dataclasses import dataclass


class Point:
    def __init__(self, x: int, y: int = 0):
        self.x = x
        self.y = y


class Named(Point):
    def __init__(self, name: str):
        super().__init__(1, 2)
        self.name = name
        if name == "":
            return
        self.name = name.title()


class Empty:
    def __init__(self):
        self.items: list[int] = []


class Holder[T]:
    def __init__(self, value: T):
        self.value = value


class Early:
    def __init__(self, n: int):
        self.n = n
        if n > 3:
            return None
        self.n = -n


class Failing(Exception):
    def __init__(self, code: int):
        super().__init__(f"code {code}")
        self.code = code


named = Named("ada")
print(named.name, named.x, named.y, Empty().items, Holder(3).value, Holder("a").value, Early(5).n, Early(1).n)
try:
    raise Failing(3)
except Failing as e:
    print(e, e.code)
