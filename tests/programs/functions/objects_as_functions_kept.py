"""Objects that are functions too, and that keep others alive: a call inside of a call."""

from collections.abc import Callable


class Twice:
    def __init__(self, f: Callable[[int], int]) -> None:
        self.f = f
        self.d: dict[int, int] = {}

    def __call__(self, a: int) -> int:
        if a not in self.d:
            self.d[a] = self.f(a) * 2
        return self.d[a]


def give(f: Callable[[int], int], a: int) -> Callable[[], int]:
    return lambda: f(a)


def double(n: int) -> int:
    return n * 2


t = Twice(double)
print(give(t, 4)())


class Add:
    def __init__(self, n: int, f: Callable[[int], int] | None) -> None:
        self.n = n
        self.f = f

    def __call__(self, a: int) -> int:
        total = 0
        for i in range(a):
            total += i * self.n
            if total > 100:
                total //= 3
        if self.f is not None:
            return self.f(total)
        return total


def use(f: Callable[[int], int]) -> int:
    return f(10)


print(use(Add(3, None)), use(Add(3, Add(4, None))), use(lambda x: x))
