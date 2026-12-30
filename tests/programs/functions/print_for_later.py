"""`print` as a value: in variables, lists, defaults, and for a function that passes everything on."""

import sched
import time
from typing import Callable


def later[**P, R](function: Callable[P, R], *args: P.args, **kwargs: P.kwargs) -> Callable[[], R]:
    return lambda: function(*args, **kwargs)


later(print, "a", 1, sep="-")()
later(print)()

show: Callable[[int], None] = print
show(3)


def each(words: list[str], use: Callable[[str], object]) -> None:
    for word in words:
        use(word)


each(["a", "b"], print)
both: list[Callable[[str], None]] = [print, print]
for one in both:
    one("x")


class Machine:
    def __init__(self, log: Callable[[str], None] = print) -> None:
        self.log = log


Machine().log("from a default")
Machine(print).log("by place")
Machine(log=print).log("by name")


def finish(callback: Callable[[], None] | None = None) -> None:
    if callback is not None:
        callback()


finish(print)


def note(*words: str, end: str = "!") -> None:
    print(*words, sep="+", end=end + "\n")


timer = sched.scheduler(time.monotonic, time.sleep)
timer.enter(0.001, 1, print, ("done",))
timer.enter(0.002, 1, note, ("one", "two"))
timer.enter(0.003, 1, note)
timer.run()
