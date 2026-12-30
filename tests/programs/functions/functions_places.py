"""Functions that come from lists, results and loops, and what they keep alive."""

from collections.abc import Callable


def plain() -> Callable[[int], int]:
    return abs


def maybe(x: int) -> Callable[[int], int] | None:
    if x > 1:
        return abs
    return None


def several(k: int) -> list[Callable[[int], int]]:
    return [lambda a, k=k: a + k, lambda a: a * k, abs]


print(plain()(-4), [f(-2) for f in several(3)])
if h := maybe(2):
    print(h(-9))

# At the level of the module, a loop leaves its variables behind.
kept: list[Callable[[], int]] = []
for i in [1, 2, 3]:
    if i > 1:
        late = i * 100
        kept.append(lambda: late + i)
print([f() for f in kept])
for n in range(2):

    def tail(x: int) -> int:
        return n * x

    double = lambda x: tail(x) * 2
    print(double(4), tail(6))
others: list[Callable[[int], int]] = [abs, (lambda a: base) if (base := 10) else abs]
print([f(-1) for f in others], base)


# Two functions have variables that others change, and one is inside of the other.
def outer(p: int) -> int:
    def middle(x: int) -> int:
        def inner() -> int:
            return y

        y = x + 1
        return p + inner()

    first = middle((p := 5))

    def last() -> int:
        return q

    q = first * 2
    return last() + p


print(outer(1))


class Handlers:
    def __init__(self, first: Callable[[int], int]) -> None:
        self.all: list[Callable[[int], int]] = [first]

    def on(self, f: Callable[[int], int]) -> Callable[[int], int]:
        self.all.append(f)
        return f

    def fire(self, x: int) -> int:
        return x + 1


# It owns itself, next to a function that nobody has to own.
for _ in range(3):
    handlers = Handlers(abs)
    handlers.on(handlers.fire)
    print([f(-3) for f in handlers.all])
