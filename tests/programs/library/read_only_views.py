"""`MappingProxyType`, and the types of generators and coroutines."""

import types
import sys
from types import CoroutineType, GeneratorType, AsyncGeneratorType, NoneType, EllipsisType, MappingProxyType
from collections.abc import Generator, Mapping
import dataclasses
from dataclasses import dataclass, field

def gen(n: int) -> Generator[int]:
    yield from range(n)

async def later() -> int:
    return 5

g = gen(3)
print(isinstance(g, GeneratorType), isinstance(g, types.GeneratorType), next(g))
c = later()
print(isinstance(c, CoroutineType))
c.close()
print(isinstance(None, NoneType))

DEFAULTS = MappingProxyType({"a": 1, "b": 2})
def total(values: Mapping[str, int]) -> int:
    return sum(values.values())
print(total(DEFAULTS), {**DEFAULTS, "c": 3}, "a" in DEFAULTS, list(DEFAULTS), DEFAULTS.get("z", 0), len(DEFAULTS))
@dataclass(frozen=True)
class Config:
    name: str
    extra: MappingProxyType[str, int] = MappingProxyType({})
    more: MappingProxyType[str, int] = field(default_factory=lambda: MappingProxyType({"x": 1}))
k = Config(sys.argv[0][:0])
print(k, k.extra, k.more["x"])
try:
    print(DEFAULTS["q"])
except KeyError as e:
    print("KeyError", e)
d = {"n": 1}
view = types.MappingProxyType(d)
d["m"] = 2
print(view, view["m"], sorted(view.items()), view | {"z": 1}, view == {"n": 1, "m": 2})
print(type(view).__name__)
for key in view:
    print(key)
print(dict(view), view.copy())

# Everything else that a dictionary gives.
other = MappingProxyType(view)
print(list(reversed(view)), other == view, other != d, view | other, d | view, str(view), view.get("n"), view.get("none"), view.get("none", 7))
print(view.keys(), view.values(), view.items(), list(view.keys()), sum(view.values()), "m" in view.keys(), len(view.items()))
d["late"] = 3
print(other, other["late"], len(other))
