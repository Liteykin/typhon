"""The module `time`, of which only a few answers are the same twice."""

import time
from time import perf_counter, sleep

start = time.perf_counter()
wall = time.time()
cpu = time.process_time()
sleep(0.05)
time.sleep(0)
time.sleep(True * 0)
passed = perf_counter() - start
print(passed >= 0.05, time.time() - wall >= 0.049, time.process_time() - cpu < passed)
print(
    time.time_ns() > 1_700_000_000 * 10**9,
    time.monotonic() > 0.0,
    time.monotonic_ns() <= time.monotonic_ns(),
    time.perf_counter_ns() > 0,
)
print(time.thread_time() >= 0.0, time.thread_time_ns() >= 0, time.process_time_ns() >= 0)
print(
    time.strftime("%Y-%m-%d %H é %%"),
    repr(time.strftime("")),
    len(time.ctime()),
    time.strftime("%Y" * 300)[:12],
    time.strftime("a\0b"),
)
print(time.ctime()[:16] == time.strftime("%a %b %e %H:%M"))
for length in [-1.0, -0.5, float("nan"), float("inf"), 1e30, -1e30]:
    try:
        time.sleep(length)
    except (ValueError, OverflowError) as error:
        print(length, type(error).__name__, error)
