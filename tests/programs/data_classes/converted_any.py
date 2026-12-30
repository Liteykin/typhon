"""`asdict` and `astuple` for data classes that are only known to be something."""

import json
from dataclasses import asdict, astuple, dataclass, field, is_dataclass
from typing import Any
@dataclass
class P:
    x: int
@dataclass
class Q(P):
    y: list[P] = field(default_factory=list)
    z: dict[str, P] = field(default_factory=dict)
    t: tuple[P, int] = (P(1), 2)
@dataclass
class Tree:
    name: str
    left: "Tree | None" = None
    right: "Tree | None" = None
class Encoder(json.JSONEncoder):
    def default(self, o: Any) -> Any:
        if is_dataclass(o) and not isinstance(o, type):
            return asdict(o)
        return super().default(o)
q = Q(1, [P(2)], {"a": P(3)})
print(json.dumps({"q": q, "t": Tree("a", Tree("b"))}, cls=Encoder))
things: list[Any] = [P(1), q, Tree("r", Tree("s"), Tree("t"))]
for o in things:
    print(asdict(o))
    print(astuple(o))
more: list[Any] = [3, "a", None, [P(1)]]
for o in more:
    try:
        print(asdict(o))
    except TypeError as e:
        print(e)
    try:
        print(astuple(o))
    except TypeError as e:
        print(e)
print(asdict(q, dict_factory=lambda pairs: {k: v for k, v in pairs if v != 1}))
print(astuple(q, tuple_factory=list))
a: Any = q
d = asdict(a)
d["y"].append(1)
print(len(q.y), len(d["y"]))
