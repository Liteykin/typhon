# Only on Unix: it needs a terminal of its own.
"""`getpass` in a terminal, with a terminal only as its input, and without any."""

import fcntl
import getpass
import os
import sys
import termios
from collections.abc import Callable


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (EOFError, OSError) as error:
        return type(error).__name__


def in_a_child(terminal: str, of: Callable[[], object], typed: bytes) -> None:
    """Runs a function in a session of its own, and types something once it has asked."""
    outer, inner = os.openpty()
    reads, writes = os.pipe()
    waits, holds = os.pipe()
    sys.stdout.flush()
    child = os.fork()
    if child == 0:
        os.close(outer)
        os.setsid()
        if terminal == "own":
            fcntl.ioctl(inner, termios.TIOCSCTTY, 0)
        source = inner
        if terminal == "none":
            source, end = os.pipe()
            os.write(end, typed)
            os.close(end)
        os.dup2(source, 0)
        os.dup2(inner, 2)
        found = said(of)
        is_visible = termios.tcgetattr(inner)[3] & termios.ECHO != 0
        os.write(writes, f"{found} {is_visible}".encode())
        os.close(writes)
        os.write(inner, b"!")
        # The terminal goes away together with this child, so somebody has to read all of it first.
        os.close(holds)
        os.read(waits, 1)
        os._exit(0)
    os.close(writes)
    shown = b""
    if terminal != "none":
        while not shown.endswith(b": "):
            shown += os.read(outer, 100)
        os.write(outer, typed)
    with open(reads) as told:
        found = told.read()
    while not shown.endswith(b"!"):
        shown += os.read(outer, 1000)
    os.close(holds)
    os.waitpid(child, 0)
    for one in (outer, inner, waits):
        os.close(one)
    # A warning also shows a line of the library.
    lines = [line.partition("GetPassWarning: ")[2] or line for line in shown.decode().splitlines() if line[:2] != "  "]
    print(terminal, typed, found, lines)


for terminal in ("own", "input", "none"):
    in_a_child(terminal, getpass.getpass, b"secret\n")
    in_a_child(terminal, lambda: getpass.getpass("Word: "), "w\u00f6rd \n".encode())
    in_a_child(terminal, lambda: getpass.getpass("Nothing: "), b"\n")
    in_a_child(terminal, lambda: getpass.getpass("End: "), b"" if terminal == "none" else b"\x04")
    in_a_child(terminal, lambda: getpass.getpass("Here: ", sys.stderr), b"secret\n")
os.environ.update(LOGNAME="", USER="", LNAME="somebody", USERNAME="other")
print(getpass.getuser(), issubclass(getpass.GetPassWarning, UserWarning))


def name_from_environment() -> None:
    for name in ("LOGNAME", "USER", "LNAME", "USERNAME"):
        os.environ[name] = ""
    os.environ["USERNAME"] = "somebody"
    print(getpass.getuser())


name_from_environment()
