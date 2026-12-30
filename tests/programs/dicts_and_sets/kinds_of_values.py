"""A `TypedDict` for each kind of shape, told apart by a `Literal` in one of its keys."""

from dataclasses import dataclass
from typing import Literal, TypedDict


class Circle(TypedDict):
    kind: Literal["circle"]
    radius: float


class Box(TypedDict):
    kind: Literal["box"]
    width: float
    height: float


class Label(TypedDict):
    kind: Literal["label", "title"]
    text: str


type Shape = Circle | Box | Label


def show(shape: Shape) -> str:
    match shape["kind"]:
        case "circle":
            return f"circle {shape['radius']}"
        case "box":
            return f"box {shape['width'] * shape['height']}"
        case "label" | "title":
            return f"text {shape['text'].upper()}"


def size(shape: Shape) -> float:
    if "radius" in shape:
        return shape["radius"]
    elif shape["kind"] in ("label", "title"):
        return float(len(shape["text"]))
    else:
        return shape["width"]


shapes: list[Shape] = [
    {"kind": "circle", "radius": 1.5},
    {"kind": "box", "width": 2.0, "height": 4.0},
    {"kind": "title", "text": "hey"},
    Circle(kind="circle", radius=9.0),
]
for shape in shapes:
    print(show(shape), size(shape), shape["kind"], shape)


@dataclass
class Add:
    op: Literal["+"]
    left: "Node"
    right: "Node"


@dataclass
class Number:
    value: int
    op: Literal["n"] = "n"


Node = Add | Number


def run(node: Node) -> int:
    if node.op == "+":
        return run(node.left) + run(node.right)
    return node.value


def name(node: Node) -> str:
    match node.op:
        case "+":
            return f"({name(node.left)} + {name(node.right)})"
        case "n":
            return str(node.value)


tree = Add("+", Number(3), Add("+", Number(4), Number(5)))
print(run(tree), name(tree))


@dataclass
class Holder:
    shape: Shape
    names: list[int | None]
    pair: tuple[int | None, str | int]
    options: dict[str, int | None]


h = Holder({"kind": "box", "width": 1.0, "height": 1.0}, [1, None, 3], (4, "x"), {"a": 1, "b": None})
if h.shape["kind"] == "box":
    print(h.shape["width"] + h.shape["height"])
h.shape = shapes[0]
if h.shape["kind"] != "box":
    print(h.shape["kind"])
if h.names[0] is not None:
    print(h.names[0] + 1)
    h.names[0] = None
    print(h.names[0])
if h.names[2] is not None and h.names[2] > 2:
    h.names[2] += 10
    print(h.names)
if h.pair[0]:
    print(h.pair[0] * 2)
if isinstance(h.pair[1], str):
    print(h.pair[1].upper())
if h.options["a"] is not None:
    print(h.options["a"] + 1)
    h.options["a"] += 1
    h.options.update({"a": None})
    print(h.options["a"])
row: list[int | float | str] = [1, 2.5, "x"]
if isinstance(row[0], int):
    row[0] += 1
    row[0] *= 1.5
    print(row[0], row)
if isinstance(row[2], str):
    row[2] += "y"
    print(row[2].upper(), row)


class A(TypedDict):
    a: int


class B(TypedDict):
    b: int


def either(x: A | B) -> int:
    print("a" in x and x["a"] > 1, "a" not in x or x["a"] > 0)
    return x["a"] if "a" in x else x["b"]


print(either({"a": 1}), either({"b": 2}))
