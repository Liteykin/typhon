"""Types that contain themselves next to classes, functions and tuples."""

import copy
import json
from collections import defaultdict
from dataclasses import dataclass, field
from typing import Callable, Iterator, Optional

type Json = dict[str, Json] | list[Json] | str | int | float | bool | None
type Expr = int | str | tuple[str, Expr, Expr]
type Action = Callable[[], None] | list[Action]


@dataclass
class Leaf:
    value: int


@dataclass
class Branch:
    left: "Tree"
    right: "Tree"
    note: Json = None


type Tree = Leaf | Branch | list[Tree]


def total(tree: Tree) -> int:
    match tree:
        case Leaf(value):
            return value
        case Branch(left, right):
            return total(left) + total(right)
        case list():
            return sum(total(t) for t in tree)


tree: Tree = Branch(Leaf(1), [Leaf(2), Branch(Leaf(3), [], {"a": [1]}), []], "x")
print(total(tree), tree)
twin = copy.deepcopy(tree)
print(twin == tree, twin is tree)


def run(action: Action) -> None:
    if isinstance(action, list):
        for part in action:
            run(part)
    else:
        action()


run([lambda: print("a"), [lambda: print("b"), []]])


def evaluate(e: Expr, names: dict[str, int]) -> int:
    match e:
        case int():
            return e
        case str():
            return names[e]
        case ("+", a, b):
            return evaluate(a, names) + evaluate(b, names)
        case ("*", a, b):
            return evaluate(a, names) * evaluate(b, names)
        case (op, _, _):
            raise ValueError(op)


e: Expr = ("+", 1, ("*", "x", ("+", 2, "x")))
print(evaluate(e, {"x": 5}), e, hash(e) == hash(("+", 1, ("*", "x", ("+", 2, "x")))), e == ("+", 1, 2))
try:
    evaluate(("-", 1, 2), {})
except ValueError as problem:
    print(repr(problem))


def simplify(e: Expr) -> Expr:
    if not isinstance(e, tuple):
        return e
    op, a, b = e
    a, b = simplify(a), simplify(b)
    if isinstance(a, int) and isinstance(b, int):
        return a + b if op == "+" else a * b
    return (op, a, b)


print(simplify(("+", ("*", 2, 3), ("+", "y", ("+", 1, 1)))))


def describe(data: Json) -> str:
    match data:
        case {"kind": "point", "at": [x, y]}:
            return f"point {x} {y}"
        case {"kind": str(kind)}:
            return f"{kind} {len(data)}"
        case [first, *others]:
            return f"{describe(first)} and {len(others)} more"
        case []:
            return "nothing"
        case str() | int() | float() as plain:
            return f"plain {plain!r}"
        case _:
            return "?"


for text in [
    '{"kind": "point", "at": [1, 2.5]}', '{"kind": "x", "b": 1, "a": 2}', "[3, 4, 5]", "[]", "null", '"s"', "1e3"
]:
    data: Json = json.loads(text)
    print(describe(data))


def walk(data: Json, path: str = "$") -> Iterator[tuple[str, Json]]:
    todo: list[tuple[str, Json]] = [(path, data)]
    while todo:
        here, value = todo.pop()
        yield here, value
        if isinstance(value, dict):
            todo.extend((f"{here}.{k}", v) for k, v in value.items())
        elif isinstance(value, list):
            todo.extend((f"{here}[{i}]", v) for i, v in enumerate(value))


doc: Json = {"a": [1, {"b": None}], "c": "d"}
for path, value in walk(doc):
    print(path, value)
print({path: value for path, value in walk(doc) if not isinstance(value, (dict, list))})


def first[T](items: list[T], default: T) -> T:
    return items[0] if items else default


nothing: list[Json] = []
print(first(nothing, {"x": [1]}), first([doc], None))
groups: defaultdict[str, list[Json]] = defaultdict(list)
groups["x"].append(doc)
groups["x"].append(None)
print(groups, None in groups["x"], doc in groups["x"], groups["x"].index(None), doc == {"a": 1})
found: Optional[Json] = doc
print(found is doc, found is None, bool(doc), not nothing, str(doc) == repr(doc))


@dataclass
class Config:
    values: dict[str, Json] = field(default_factory=dict)

    def set(self, path: str, value: Json) -> None:
        *parents, last = path.split(".")
        at = self.values
        for name in parents:
            inner = at.setdefault(name, {})
            if not isinstance(inner, dict):
                raise TypeError(name)
            at = inner
        at[last] = value


config = Config()
config.set("a.b.c", 1)
config.set("a.b.d", [True])
config.set("e", None)
print(config, json.dumps(config.values))
try:
    config.set("e.f", 1)
except TypeError as problem:
    print(problem)
