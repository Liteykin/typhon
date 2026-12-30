# Only on Unix: Windows has fewer signals, and no timers.
import os
import signal
import subprocess
import sys
import time
from types import FrameType
from typing import Any


class TooLate(Exception):
    pass


def show(number: int, frame: FrameType | None) -> None:
    print("got", number, signal.Signals(number).name, frame is None)


def too_late(number: int, frame: object) -> None:
    raise TooLate(f"signal {number}")


class Counter:
    def __init__(self) -> None:
        self.count = 0
        self.runs = True

    def tick(self, *_: Any) -> None:
        self.count += 1

    def stop(self, number: int, frame: Any) -> None:
        self.runs = False


# What there is at the start, and what `signal` returns.
print(repr(signal.getsignal(signal.SIGTERM)), repr(signal.getsignal(signal.SIGPIPE)))
print(signal.getsignal(signal.SIGINT) is signal.default_int_handler)
print(repr(signal.signal(signal.SIGTERM, show)), signal.getsignal(signal.SIGTERM) is show)
os.kill(os.getpid(), signal.SIGTERM)
print("after it")
print(signal.signal(signal.SIGTERM, signal.SIG_IGN) is show)
os.kill(os.getpid(), signal.SIGTERM)
print("nothing happened", signal.getsignal(signal.SIGTERM))
signal.signal(signal.SIGUSR1, lambda number, frame: print("lambda", number == signal.SIGUSR1))
signal.raise_signal(signal.SIGUSR1)
highest = signal.NSIG - 1
signal.signal(highest, lambda number, frame: print("the highest", number == highest))
signal.raise_signal(highest)

# A loop that a signal ends, by an attribute or by an exception.
counter = Counter()
signal.signal(signal.SIGALRM, counter.stop)
signal.setitimer(signal.ITIMER_REAL, 0.02)
rounds = 0
while counter.runs:
    rounds += 1
print("stopped", rounds > 100)
signal.signal(signal.SIGALRM, too_late)
for how in ("loop", "sleep", "program", "recursion"):
    try:
        signal.setitimer(signal.ITIMER_REAL, 0.02)
        if how == "loop":
            while True:
                rounds += 1
        elif how == "sleep":
            time.sleep(5)
        elif how == "program":
            subprocess.run(["sleep", "5"])
        else:

            def fibonacci(n: int) -> int:
                return n if n < 2 else fibonacci(n - 1) + fibonacci(n - 2)

            print(fibonacci(80 + len(sys.argv)))
    except TooLate as error:
        print(how, "is too late:", error)

# A signal that comes while a program starts ends the waiting for it too.
for wait in (0.0005, 0.001, 0.002, 0.004):
    try:
        signal.setitimer(signal.ITIMER_REAL, wait)
        subprocess.run(["sleep", "1"])
    except TooLate as error:
        print("starting is too late:", error)

# A sleep goes on after a signal, and a timer comes again.
signal.signal(signal.SIGALRM, counter.tick)
print(signal.setitimer(signal.ITIMER_REAL, 0.01, 0.01))
start = time.monotonic()
time.sleep(0.1)
print(0.1 <= time.monotonic() - start < 2)
# A busy computer may miss some.
while counter.count < 3 and time.monotonic() - start < 10:
    time.sleep(0.01)
print(counter.count >= 3)
left, again = signal.setitimer(signal.ITIMER_REAL, 0)
print(0 <= left < 0.02, again, signal.getitimer(signal.ITIMER_REAL))
print(signal.alarm(20), signal.alarm(0), signal.alarm(0))

# Signals that have to wait.
signal.signal(signal.SIGUSR1, show)
print(signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGUSR1]))
os.kill(os.getpid(), signal.SIGUSR1)
print("not yet", signal.sigpending())
print(signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGUSR1}), signal.sigpending())
signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGUSR2])
os.kill(os.getpid(), signal.SIGUSR2)
print(signal.sigwait([signal.SIGUSR2]) is signal.SIGUSR2)

# `KeyboardInterrupt` comes from a function too.
try:
    signal.raise_signal(signal.SIGINT)
except KeyboardInterrupt as interrupt:
    print("interrupted", repr(interrupt))

# Names, and what isn't allowed.
print(repr(signal.SIGINT), signal.SIGINT, signal.Signals["SIGHUP"].value, signal.Signals(15) == 15)
print(signal.SIGKILL in signal.valid_signals(), signal.strsignal(signal.SIGHUP) is None, signal.Handlers(1).name)
for number in (0, 1000, int(signal.SIGKILL)):
    try:
        signal.signal(number, show)
    except (ValueError, OSError) as error:
        print(type(error).__name__, error)
for test in range(5):
    try:
        if test == 0:
            signal.signal(signal.SIGTERM, 5)
        elif test == 1:
            print(signal.getsignal(500))
        elif test == 2:
            signal.setitimer(7, 1.0)
        elif test == 3:
            signal.setitimer(signal.ITIMER_REAL, -1)
        else:
            print(signal.Signals(99))
    except signal.ItimerError as error:
        print("ItimerError", error, error.args if test > 9 else "")
    except (TypeError, ValueError) as error:
        print(type(error).__name__, error)
child = subprocess.Popen(["sleep", "5"])
child.send_signal(signal.SIGTERM)
print(child.wait() == -signal.SIGTERM)
