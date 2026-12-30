"""`__new__` in ways that Python does something else with than people think."""

from dataclasses import dataclass, field


class A:
    def __new__(cls) -> "A":
        return super().__new__(5)


class B:
    def __new__(cls) -> "B":
        cls = A
        return super().__new__(cls)


class C:
    def __new__(cls, size: int) -> "C":
        return super().__new__(cls)

    def __init__(self, size: str) -> None:
        self.size = size


class D:
    def __new__(cls) -> "int | D":
        return 5


@dataclass
class E:
    items: list[int] = field(default_factory=list)

    def __new__(cls) -> "E":
        made = super().__new__(cls)
        print(made.items)
        return made


class F:
    size: int

    def __new__(cls, values: list[int]) -> "F":
        made = super().__new__(cls)
        made.size = sum(values)
        return made

    def __init__(self, values: list[int]) -> None:
        self.values = values


print(A(), B(), C(1), D(), E(), F(x for x in [1]))
