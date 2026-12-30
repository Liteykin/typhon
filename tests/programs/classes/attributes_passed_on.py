"""A `__getattr__` that gives what another object has."""

import sys
from typing import Any


class Engine:
    def __init__(self, power: int) -> None:
        self.power = power
        self.name = "engine"

    def start(self, speed: int) -> str:
        return f"{self.name} at {speed + self.power}"

    @property
    def double(self) -> int:
        return self.power * 2


class Proxy:
    def __init__(self, target: Engine) -> None:
        self._target = target
        self.asked: list[str] = []

    def __getattr__(self, name: str) -> Any:
        self.asked.append(name)
        return getattr(self._target, name)


n = len(sys.argv)
proxy = Proxy(Engine(n))
print(proxy.power, proxy.name, proxy.double)
print(proxy.start(5))
print(proxy.asked)
print(hasattr(proxy, "power"), hasattr(proxy, "missing"), getattr(proxy, "missing", 3))
word = "name" if n < 5 else "other"
print(getattr(proxy, word), getattr(proxy, "asked"))
try:
    proxy.nothing
except AttributeError as error:
    print(error)
try:
    print(getattr(proxy, word + "s"))
except AttributeError as error:
    print(error)
