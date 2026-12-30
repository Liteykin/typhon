"""`sched` with a clock of its own, so that nothing really waits."""

import sched
import time

now = 100.0
waits: list[int | float] = []


def clock() -> float:
    return now


def wait(seconds: int | float) -> None:
    global now
    waits.append(seconds)
    if seconds > 0:
        now += seconds


def say(what: str) -> None:
    print(now, what)


def pair(a: int, b: str) -> int:
    print(now, a, b)
    return a


def triple(a: int, b: str, c: float) -> None:
    print(now, a, b, c)


def again() -> None:
    print(now, "again")
    if now < 106:
        events.enter(2.5, 1, again)


events = sched.scheduler(clock, wait)
print(events.empty(), events.run())
events.enter(3, 1, say, argument=("three",))
events.enter(1, 2, say, ("one, later",))
events.enter(1, 1, say, ("one, first",))
events.enter(1, 1, pair, (7, "x"))
events.enterabs(102.0, 1, again)
events.enter(1.5, 1, triple, (8, "y", 2.5))
events.enterabs(101.75, 1, triple, (9, "z", 0.5))
gone = events.enter(2, 1, say, ("never",))
print(len(events.queue), [event.time for event in events.queue], gone.time, gone.priority, gone.sequence)
events.cancel(gone)
try:
    events.cancel(gone)
except ValueError as error:
    print("ValueError")
print(events.run(blocking=False), len(events.queue))
print(events.run(), events.empty(), waits)

real = sched.scheduler(time.monotonic, time.sleep)
start = time.monotonic()
real.enter(0.02, 1, print, ("done",))
real.run()
print(0.02 <= time.monotonic() - start < 5)
