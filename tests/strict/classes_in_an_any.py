from typing import Any


class Plugin:
    name = "plugin"

    def __init__(self, text: str = "") -> None:
        self.text = text

    def __repr__(self) -> str:
        return f"Plugin({self.text!r})"


kinds: list[Any] = [Plugin, int]


def describe(kind: Any) -> str:
    return "plugin" if kind is Plugin else "number" if kind == int else "other"


for kind in kinds:
    print(describe(kind), isinstance(kind, type))
    print(kind.name)
    print(isinstance(5, kind))
    print(kind("5"))
names: dict[type, str] = {int: "i", Plugin: "p"}
print(names.get(int), names.get(type("a"), "none"))
