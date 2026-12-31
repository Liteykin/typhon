# Only on Unix: there are no sockets on Windows yet.
"""Waiting for one of several files."""

import errno
import os
import select
import selectors
import socket
import subprocess
import sys
import time
from collections.abc import Callable
from typing import Any


def attempt(what: Callable[[], Any]) -> None:
    try:
        print(repr(what()))
    except (OSError, ValueError, TypeError, RuntimeError, KeyError) as error:
        print(type(error).__name__, str(error).replace(f"fd={left.fileno()}", "fd=N").replace(f"FD {left.fileno()}", "FD N"))


n = len(sys.argv)
left, right = socket.socketpair()
other_left, other_right = socket.socketpair()

# `select`, with files and with numbers.
print(select.select([left, right], [], [], 0), [len(part) for part in select.select([], [left, right], [], 0)])
right.sendall(b"x")
reads, writes, others = select.select([right, left, other_left], [other_left], [left], n)
print(len(reads), reads[0] is left, len(writes), writes[0] is other_left, others)
numbers = select.select([left.fileno(), right.fileno()], [], [])
print(numbers[0] == [left.fileno()], numbers[1:])
start = time.monotonic()
print(len(select.select([right], [], [], 0.03)[0]), time.monotonic() - start >= 0.03)
attempt(lambda: len(select.select([right], [], [], -n)))
attempt(lambda: len(select.select([-n], [], [], 0)))
attempt(lambda: len(select.select([1023 + n], [], [], 0)))
print(select.select([], [], [], 0.001))

# `poll`
poll = select.poll()
poll.register(left)
poll.register(right.fileno(), select.POLLOUT)
found = poll.poll()
print([number == left.fileno() for number, _ in found], [events for _, events in found])
poll.modify(left, select.POLLIN)
poll.unregister(right)
print([events for _, events in poll.poll(5)])
print(left.recv(9), poll.poll(0), poll.poll(1.5))
attempt(lambda: poll.unregister(5000 + n))
try:
    poll.modify(5000 + n, select.POLLIN)
except OSError as error:
    print(type(error).__name__, error.errno == errno.ENOENT)

# Selectors.
for selector in (selectors.DefaultSelector(), selectors.PollSelector(), selectors.SelectSelector()):
    key = selector.register(left, selectors.EVENT_READ, "the left one")
    print(key.fd == left.fileno(), key.events, key.data, key.fileobj is left)
    selector.register(other_left, selectors.EVENT_READ, data=n)
    print(len(selector.select(0)), len(selector.select(-n)), len(selector.select(0.001)))
    right.sendall(b"to the left")
    for key, events in selector.select():
        print(key.data, events, key.fd == left.fileno())
        if isinstance(key.fileobj, socket.socket):
            print(key.fileobj.recv(100))
    other_right.sendall(b"1")
    right.sendall(b"2")
    print(sorted(str(key.data) for key, _ in selector.select(n)))
    left.recv(5)
    other_left.recv(5)
    attempt(lambda: selector.register(left, selectors.EVENT_READ))
    attempt(lambda: selector.register(right, 0))
    attempt(lambda: selector.register(right, 4 * n))
    attempt(lambda: selector.unregister(5000 + n))
    attempt(lambda: selector.get_key(5000 + n))
    attempt(lambda: selector.modify(5000 + n, 1))
    attempt(lambda: selector.register(-n, 1))
    print(selector.modify(left, selectors.EVENT_WRITE, "to write").events, [k.data for k, _ in selector.select(0)])
    print(selector.modify(left, selectors.EVENT_WRITE, "again").data, selector.get_key(left).data)
    print(selector.unregister(left).data, len(selector.select(0)))
    files = selector.get_map()
    print(files is not None and (len(files), other_left in files, left in files, files[other_left].data))
    selector.close()
    print(selector.get_map() is None)
    attempt(lambda: selector.get_key(left))

# The output of another program, as it comes.
process = subprocess.Popen(["sh", "-c", "echo one; sleep 0.02; echo two"], stdout=subprocess.PIPE)
assert process.stdout is not None
print(repr(process.stdout).split("name=")[0])
parts = b""
with selectors.DefaultSelector() as waiting:
    waiting.register(process.stdout, selectors.EVENT_READ)
    is_open = True
    while is_open:
        for key, _ in waiting.select(timeout=10):
            part = os.read(key.fd, 100)
            parts += part
            is_open = len(part) > 0
print(parts, process.wait())
for one in (left, right, other_left, other_right):
    one.close()
