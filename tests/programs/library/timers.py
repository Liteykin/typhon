"""`Timer` counts how long statements take."""
import timeit
from timeit import Timer

runs: list[int] = []


def step() -> None:
    runs.append(1)


timer = Timer(step)
print(timer.timeit(number=3) >= 0, len(runs), len(timer.repeat(repeat=2, number=4)), len(runs))
print(Timer("x = 1 + 1", "pass").timeit(100) >= 0, Timer().timeit(10) >= 0)
count, taken = Timer(step, step).autorange()
print(count in (1, 2, 5) or count % 10 == 0, taken >= 0.2, timeit.default_repeat, timeit.default_number)
moments = iter([1.0, 3.5, 10.0, 12.0])
print(Timer(step, timer=lambda: next(moments)).repeat(2, 1))
