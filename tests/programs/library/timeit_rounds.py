"""`timeit` with functions and with code in texts. Only what happens around the times is printed."""

import sys
import timeit
import timeit as clock
from timeit import default_timer, repeat
from timeit import timeit as measure

big = 10**30
pair = (1, 2.5, "x", True)
grid = [[1, 2], [3]]
calls = [0]
now = [0.0]


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def size(self, factor: int) -> int:
        return (self.x * self.x + self.y * self.y) * factor


def square(x: int) -> int:
    return x * x


def mix(p: tuple[int, float, str, bool], maybe: int | None, either: int | str) -> tuple[int, str]:
    return p[0] + (maybe or 0), p[2] + str(either)


def show(name: str) -> None:
    calls[0] += 1
    print(name, calls[0], end="; ")


def factorial(n: int) -> int:
    return 1 if n < 2 else n * factorial(n - 1)


def tick() -> float:
    now[0] += 1.5
    return now[0]


def spin(n: int) -> int:
    a, b = 0, 1
    for _ in range(n):
        a, b = b, (a + b) % 1000007
    return a


def spin_often() -> None:
    spin(1000)


def order() -> None:
    timeit.timeit("show('text')", setup="from __main__ import show", number=3)
    print()
    measure("z.show(str(len(z.grid)))", "import __main__ as z", number=2)
    print()
    print(len(repeat("show('r')", "show('s')", repeat=2, number=2, globals=globals())))
    timeit.timeit(lambda: show("x"), lambda: show("set up"), number=2)
    print()
    timeit.timeit(lambda: show("x"), "import __main__; __main__.calls[0] = 0", number=2)
    print()
    timeit.timeit("print(1); print(2)", lambda: show("set up"), number=1)
    clock.repeat(setup="print('only set up')", number=1, repeat=2)
    timeit.timeit("show('never')", "show('once')", globals=globals(), number=-1)
    print()


def times(size: int) -> None:
    values = list(range(size))
    print(measure(lambda: sum(values), timer=tick, number=2), measure(lambda: values.append(1), timer=tick, number=4))
    print(
        len(values), measure(tick, tick, tick, 3), timeit.timeit(timer=tick, number=2), repeat(tick, tick, tick, 2, 1)
    )
    print(measure("pass", timer=tick, number=3), measure("square(2)", "square(1)", tick, 5, globals()))
    print(repeat("pass", "pass", tick, 4, 1), repeat(timer=tick, number=1, repeat=2), measure("", tick, tick, 1))
    print(measure(setup=tick, timer=tick, number=2), repeat(tick, timer=tick, repeat=2, number=1), repeat(setup=tick, timer=tick, repeat=3, number=2))
    print(repeat("pass", tick, tick, 2, 3), repeat(tick, "pass", tick, 2, 3))


setup = """
from random import randint
from __main__ import grid, square
total = 0
"""
code = "total += square(randint(1, 5))" " + len(grid)"
texts = [
    measure(code, setup, number=10),
    min(repeat(setup=setup, stmt=code, number=10, repeat=2)),
    measure("square(big)", globals=globals(), number=10),
    measure("square(3037000500)", globals=globals(), number=10),
    measure("big + 1", globals=globals(), number=10),
    measure("x = factorial(30); y = square(x) + big", globals=globals(), number=10),
    measure("mix(pair, None, 5); mix(pair, 3, 'z')", globals=globals(), number=10),
    measure("p = Point(1, 2); q = p.size(2); q == 10", globals=globals(), number=10),
    measure("x = 1.5\nwhile x < 100: x *= 2", number=10),
    measure("for c in 'abc':\n    d: str | None = c\nelse:\n    d = None", number=10),
    measure("try:\n    int('x')\nexcept ValueError as e:\n    pass", number=10),
    measure("''.join(sorted(s))", "s = 'hello'", number=10),
    measure("d[1] = 2; del d[1]", "d: dict[int, int] = {}", number=10),
    measure("def f() -> int:\n    return 5\nf()", number=10),
    measure("lambda: 5", number=10),
    clock.timeit("import random; random.random()", number=10),
]
print(all(time >= 0 for time in texts), len(texts), default_timer() > 0)
order()
times(len(sys.argv) + 3)

# Python puts spaces before each line of the code, also inside of longer texts.
measure("x = '''a\nb'''", "s = '''c\n  d'''; print(repr(s))", number=1)
measure("x = '''a\nb'''; print(repr(x))", number=1)
measure("if 1:\n\tprint('tab')\n# note\n\nelse:\n\tpass", "# only", number=1)
total = 0
word = "constant"
measure("global total; total += 1", globals=globals(), number=3)
measure(f"print('{word}', {5} * 3, __name__)", globals=globals(), number=1)
print(total, f"{measure('x = 5', number=3) >= 0}")

# What is measured really runs, although nobody needs its results.
print(measure("spin(1000)", globals=globals(), number=1000) > 0.0002)
print(measure("x = spin(1000)", "from __main__ import spin", number=1000) > 0.0002)
print(measure(lambda: spin(1000), number=1000) > 0.0002, measure(spin_often, number=1000) > 0.0002)
