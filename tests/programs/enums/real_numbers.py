"""Enums whose members are real numbers."""

import json
import math
import sys
from enum import Enum


class W(float, Enum):
    LIGHT = 0.5
    HEAVY = 2
    ALSO = 0.5


print(W.LIGHT, repr(W.LIGHT), repr(W.HEAVY), W.HEAVY.value, W.LIGHT.name, W.ALSO, W(2.0), W(0.5), W["HEAVY"])
print(W.LIGHT + 1, W.LIGHT * W.HEAVY, W.LIGHT < W.HEAVY, W.LIGHT == 0.5, f"{W.LIGHT}", f"{W.LIGHT:}|", str(W.HEAVY), float(W.HEAVY))
print(list(W), max(W), isinstance(W.LIGHT, float), int(W.HEAVY), round(W.LIGHT), -W.LIGHT, abs(W.LIGHT), W.LIGHT.is_integer())
print({W.LIGHT: 1}, hash(W.LIGHT) == hash(0.5), sorted(W, reverse=True), W.LIGHT / 3, 1 / W.HEAVY, W.HEAVY ** 2, W.HEAVY // 1, W.LIGHT % 1)
n = len(sys.argv)


class Rate(float, Enum):
    LOW = n / 4
    HIGH = n * 2
    LOWER = -1
    TEXT = "1.5"


print(list(Rate), Rate.LOW + Rate.HIGH, Rate(2.0), min(Rate), Rate.TEXT * 2)


def scale(x: float) -> float:
    return x * 2


print(scale(Rate.HIGH.value), [scale(r.value) for r in Rate], {0.5: "a"}[W.LIGHT], 0.5 in {W.LIGHT}, W.LIGHT in [0.5])
print("%.1f" % W.LIGHT, "%s" % W.LIGHT)
print(max(W.LIGHT, W.HEAVY), bool(W.LIGHT))
for w in W:
    match w:
        case W.LIGHT:
            print("light")
        case W.HEAVY:
            print("heavy", w.value.is_integer(), w.hex())
try:
    print(W(0.75))
except ValueError as e:
    print(e)
print(json.dumps({"a": W.LIGHT.value}))
print(math.sqrt(W.HEAVY.value), math.floor(W.LIGHT.value), W.LIGHT <= W.HEAVY, W.LIGHT > 1, 1 < W.HEAVY)
