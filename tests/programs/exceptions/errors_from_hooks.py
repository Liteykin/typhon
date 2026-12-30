"""Exceptions from `__repr__`, `__eq__`, `__hash__` and `__lt__`, in the middle of what called them."""


class Money:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        if self.n < 0:
            raise ValueError("debt")
        return f"${self.n}"

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Money):
            return NotImplemented
        if self.n == 13 or other.n == 13:
            raise RuntimeError("unlucky")
        return self.n == other.n

    def __hash__(self) -> int:
        if self.n == 99:
            raise KeyError("no hash")
        return hash(self.n)

    def __lt__(self, other: "Money") -> bool:
        if self.n == 7 or other.n == 7:
            raise ArithmeticError("seven")
        return self.n < other.n


def show(xs: list[Money]) -> None:
    try:
        text = str(xs)
        print(text)
    except ValueError as e:
        print("can't show", e)


show([Money(1), Money(2)])
show([Money(1), Money(-2), Money(3)])


def find(xs: list[Money], m: Money) -> None:
    try:
        print(xs.index(m), m in xs, xs.count(m))
    except ValueError:
        print("not there")
    except RuntimeError as e:
        print("other", e)


find([Money(1), Money(2)], Money(2))
find([Money(1), Money(2)], Money(5))
find([Money(1), Money(13)], Money(5))


def table(ns: list[int]) -> None:
    d: dict[Money, int] = {}
    for n in ns:
        try:
            d[Money(n)] = n
        except KeyError as e:
            print("key", e)
        except RuntimeError as e:
            print("eq", e)
    print(len(d), sum(d.values()))
    s = {Money(1)}
    try:
        s.update({Money(4), Money(5)})
        s.add(Money(99))
    except KeyError as e:
        print("set", e, len(s))


table([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 99, 14, 99, 1, 2])


def sort(ns: list[int]) -> None:
    xs = [Money(n) for n in ns]
    try:
        xs.sort()
        print(xs)
    except ArithmeticError as e:
        print("sort", e, len(xs), sorted(x.n for x in xs))
    try:
        print(max(xs))
    except ArithmeticError as e:
        print("max", e)


sort([3, 1, 2])
sort([5, 3, 9, 1, 2, 7, 8, 4, 6, 10, 12, 11])
