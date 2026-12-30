"""A tuple is a level of its own at the end of the program."""

from dataclasses import dataclass


@dataclass
class P:
    n: int

    def __del__(self) -> None:
        print("del P", self.n)


@dataclass
class Plan:
    p: P
    tasks: list[P]
    by_name: dict[str, P]
    pair: tuple[P, int]

    def __del__(self) -> None:
        print("del Plan")


p = P(1)
t = P(2)
plan = Plan(p, [t, P(3)], {"t": t}, (P(4), 5))
print("end")
pairs = [(P(10), (P(11), P(12))), (P(13), (P(14), P(15)))]
more = {"a": (P(20), 1), "b": (P(21), 2)}
both = (P(30), [P(31), P(32)], P(33))
last = P(40)
