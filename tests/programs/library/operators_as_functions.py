"""`itemgetter`, `attrgetter` and the operators of the module `operator`."""

import operator
import operator as op
from dataclasses import dataclass
from functools import reduce
from operator import add, attrgetter, itemgetter, methodcaller, mul


@dataclass
class Size:
    width: int
    height: float


@dataclass
class Box:
    name: str
    size: Size


class Vector:
    def __init__(self, x: int) -> None:
        self.x = x

    def __add__(self, other: Vector) -> Vector:
        return Vector(self.x + other.x)


boxes = [Box("b", Size(2, 1.5)), Box("a", Size(1, 2.5)), Box("c", Size(1, 0.5))]
print([box.name for box in sorted(boxes, key=attrgetter("name"))])
print([box.name for box in sorted(boxes, key=attrgetter("size.width", "size.height"))])
print(max(boxes, key=operator.attrgetter("size.height")).name)

ages = {"Ann": 31, "Bob": 25, "Cid": 31}
print(sorted(ages.items(), key=itemgetter(1)))
print(sorted(ages.items(), key=itemgetter(1, 0), reverse=True))
print(max(ages.items(), key=op.itemgetter(1))[0])
rows = [["x", "2"], ["y", "1"]]
rows.sort(key=itemgetter(-1))
print(rows, list(map(itemgetter(0), rows)))
print(list(map(methodcaller("upper"), ["a", "b"])), [methodcaller("split", ",", 1)(text) for text in ["a,b,c", "d"]])
people = [{"name": "Ann", "town": "Rome"}, {"name": "Al", "town": "Bern"}]
print(sorted(people, key=itemgetter("town")), itemgetter("name")(people[0]))

print(reduce(mul, [1, 2, 3, 4]), reduce(operator.mul, [1.5, 2.0], 1.0), reduce(op.or_, [1, 2, 4]))
print(reduce(op.or_, [{1}, {2}]), reduce(add, [[1], [2, 3]]), reduce(add, ["a", "b"]))
print(reduce(add, [Vector(1), Vector(2)]).x)
ops = {"+": operator.add, "-": operator.sub, "*": operator.mul}
for sign in "+-*":
    print(sign, ops[sign](7, 2))
print(add(1, 2), add("a", "b"), op.floordiv(-7, 2), op.mod(-7, 2), op.pow(2, 10), op.truediv(1, 3))
print(op.xor(5, 1), op.and_(6, 3), op.lshift(1, 4), op.rshift(16, 2), op.inv(5), op.invert(0), op.neg(3), op.pos(-3))
print(op.not_([1]), op.truth("a"), op.abs(-4), op.contains([1, 2], 2), op.getitem([5, 6], 1), op.concat([1], [2]))
print(op.eq(1, 1), op.ne(1, 1), op.lt(1, 2), op.le(2, 2), op.gt(1, 2), op.ge(1, 2))
print(list(map(add, [1, 2], [3, 4])), list(filter(op.not_, [0, 1, 2, 0])), all(map(op.lt, [1, 2], [2, 3])))


def total(add: int, mul: list[int]) -> int:
    return add + sum(mul)


print(total(1, [2]))
