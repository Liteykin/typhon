# Only on Unix: it uses `fcntl`.
"""What `time` knows about its clocks, and files that get the numbers of signals."""

import errno
import fcntl
import os
import signal
import sys
import time

for name in ("monotonic", "perf_counter", "time", "process_time", "thread_time"):
    print(name, time.get_clock_info(name))
info = time.get_clock_info("time")
print(info.implementation, info.adjustable, info.monotonic, info.resolution == time.clock_getres(time.CLOCK_REALTIME))
try:
    time.get_clock_info("sun")
except ValueError as error:
    print(error)
for set_clock in (time.clock_settime_ns, lambda clock, moment: time.clock_settime(clock, moment / 1e9)):
    try:
        set_clock(99, 5)
    except OSError as error:
        print(type(error).__name__, error, error.errno == errno.EINVAL)

reads, writes = os.pipe()
for file in (writes, 99, -1):
    try:
        print(signal.set_wakeup_fd(file))
    except (OSError, ValueError) as error:
        print(type(error).__name__, str(error).replace(str(writes), "N"))
fcntl.fcntl(writes, fcntl.F_SETFL, fcntl.fcntl(writes, fcntl.F_GETFL) | os.O_NONBLOCK)


def show(number: int, frame: object) -> None:
    print("signal", signal.Signals(number).name, os.read(reads, 10) == bytes([number]))


signal.signal(signal.SIGUSR1, show)
print(signal.set_wakeup_fd(writes))
signal.raise_signal(signal.SIGUSR1)
os.kill(os.getpid(), signal.SIGUSR1)
print(signal.set_wakeup_fd(-1, warn_on_full_buffer=False) == writes)
# Linux doesn't check the number of a thread, and CPython crashes there.
if sys.platform == "darwin":
    try:
        signal.pthread_kill(5, signal.SIGUSR1)
    except ProcessLookupError as error:
        print(error)
