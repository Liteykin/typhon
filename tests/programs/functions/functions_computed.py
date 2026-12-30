"""`map`, `sorted` and `max` with a function that an expression computes."""

from collections.abc import Callable


def adder(n: int) -> Callable[[int], int]:
    print("adder", n)

    def add(x: int) -> int:
        return x + n

    return add


def items(n: int) -> list[int]:
    print("items", n)
    return list(range(n))


class Table:
    def __init__(self) -> None:
        self.all = [adder(1), adder(2)]
        self.names: dict[str, Callable[[int], int]] = {"neg": lambda x: -x, "same": lambda x: x}

    def pick(self, i: int) -> Callable[[int], int]:
        return self.all[i]


t = Table()
print(list(map(adder(5), items(3))))
print(sorted(items(4), key=t.names["neg"]), max(items(4), key=t.names["neg"]))
print([y for x in range(2) for y in map(t.pick(x), items(2))])
print(list(filter(lambda x: x > 1, map(t.all[1], range(3)))))
up = True
print(list(map(t.all[0] if up else t.all[1], [1, 2, 3])))
total = 0
for a in map(adder(1), items(3)):
    for b in map(adder(a), items(a)):
        total += b
print(total, sum(map(adder(2), range(4))), any(map(adder(-1), [1, 1])))
print(list(map(str.upper, ["a"])), list(map(" x ".join, [["a", "b"]])), list(filter(None, [0, 1])))
xs = [3, 1, 2]
xs.sort(key=t.names["neg"], reverse=True)
print(xs, min(xs, key=adder(3)))
print(list(map(lambda x, y=len(items(2)): x + y, [1, 2])))


def gen(n: int) -> list[int]:
    return [x * 2 for x in map(adder(n), range(n)) if x % 2]


print(gen(3), gen(4))
