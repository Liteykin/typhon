"""`asdict` and `astuple` for data classes that have others in lists, dictionaries and tuples."""

import json
from dataclasses import asdict, astuple, dataclass, field


@dataclass
class Point:
    x: int
    y: int


@dataclass
class Task:
    name: str
    done: bool = False
    tags: list[str] = field(default_factory=list)


@dataclass
class Plan:
    title: str
    where: Point
    tasks: list[Task]
    by_name: dict[str, Task]
    first: Task | None = None
    pair: tuple[Point, int] = (Point(1, 2), 3)
    more: tuple[Point, ...] = ()
    hidden: float = field(default=0.5, repr=False)
    size: int = field(init=False, default=7)


p = Point(1, 2)
print(asdict(p), astuple(p))
for name, value in asdict(p).items():
    print(name, value + 1)
t = Task("a", True, ["x"])
d = asdict(t)
print(d)
t.tags.append("y")
print(d, astuple(t))
plan = Plan("P", p, [t, Task("b")], {"t": t}, None, (Point(3, 4), 5), (p, p))
print(asdict(plan))
print(astuple(plan))
plan.first = t
print(json.dumps(asdict(plan), indent=2))
print(json.dumps([asdict(task) for task in plan.tasks]))
