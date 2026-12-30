"""Types that contain each other, down to lists that hold nothing but lists."""

type Json = dict[str, Json] | list[Json] | str | int | None
type C = list[C] | D
type D = dict[str, D] | int
type E = int | list[F]
type F = str | list[E]
type G = list[G]
type H = dict[str, H]


def c(x: C) -> int:
    return x if isinstance(x, int) else len(x)


def e(x: E) -> int:
    if isinstance(x, int):
        return x
    return sum(e(z) for y in x if not isinstance(y, str) for z in y)


def g(x: G) -> int:
    return 1 + max((g(y) for y in x), default=0)


def h(x: H, indent: str = "") -> None:
    for name, below in x.items():
        print(indent + name)
        h(below, indent + "  ")


print(c([1, {"a": 2}, [3]]), c({"a": {"b": 1}}), c(7))
print(e(["a", [3, ["b", [4]]], [1]]))
print(g([[], [[]]]), g([]))
h({"a": {"b": {}, "c": {"d": {}}}, "e": {}})
nested: G = []
for _ in range(4):
    nested = [nested, []]
print(nested, g(nested), nested == [[], []])


class Box:
    def __init__(self, content: Json) -> None:
        self.content = content
        self.history: list[Json] = []

    def put(self, content: Json) -> None:
        self.history.append(self.content)
        self.content = content


box = Box(None)
box.put([1, "a"])
box.put({"x": box.content})
box.put(3)
print(box.content, box.history)
last = box.history[-1]
if isinstance(last, dict):
    inside = last["x"]
    if isinstance(inside, list):
        inside.append({"y": None})
print(box.history)
