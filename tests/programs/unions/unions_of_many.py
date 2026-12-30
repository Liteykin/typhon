"""A value with one of nine types."""


class Node:
    def __init__(self, name: str) -> None:
        self.name = name

    def __repr__(self) -> str:
        return f"Node({self.name!r})"


Value = int | str | float | bool | list[int] | dict[str, int] | Node | tuple[int, int] | None


def every(x: Value) -> str:
    if x is None:
        return "none"
    if isinstance(x, bool):
        return f"bool {x}"
    if isinstance(x, int):
        return f"int {x}"
    if isinstance(x, str):
        return f"str {x}"
    if isinstance(x, float):
        return f"float {x}"
    if isinstance(x, list):
        return f"list {sum(x)}"
    if isinstance(x, dict):
        return f"dict {len(x)}"
    if isinstance(x, Node):
        return f"node {x.name}"
    return f"tuple {x[0] + x[1]}"


all: list[Value] = [1, "a", 2.5, True, [1, 2], {"a": 1}, Node("n"), (3, 4), None]
for item in all:
    print(every(item), item)
print(all)
current: Value = 5
for item in all:
    current = item
    print(current, end=" ")
print()
print(every(current), current)
numbers: list[int | float] = [3, 1.5, 2]
print(numbers[0] < numbers[1], numbers[2] >= 2)
count: int | None | str = None
print(count)
count = "x"
print(count)
count = 4
print(count + 1)
