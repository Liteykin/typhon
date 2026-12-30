"""Runs programs that nobody has looked at, so that none of them takes all of the computer."""

import ctypes
import subprocess
import sys
import time

MEMORY = 1 << 30


def run(command: list, seconds: float, given=None, text: bool = True, **options) -> subprocess.CompletedProcess:
    """Like `subprocess.run` with all output. A program that takes longer, or more than a gigabyte, ends as one that
    was killed. It has no output then, because that depends on the speed of the computer."""
    pipe, start = subprocess.PIPE, time.monotonic()
    stdin = subprocess.DEVNULL if given is None else pipe
    process = subprocess.Popen(command, stdin=stdin, stdout=pipe, stderr=pipe, text=text, **options)
    while True:
        try:
            out, errors = process.communicate(given, timeout=0.05)
            return subprocess.CompletedProcess(command, process.returncode, out, errors)
        except subprocess.TimeoutExpired:
            given = None
        is_large = memory_of(process.pid) > MEMORY
        if is_large or time.monotonic() - start > seconds:
            process.kill()
            process.communicate()
            why = "it needs more than a gigabyte" if is_large else f"it needs more than {seconds} seconds"
            out, errors = ("", why) if text else (b"", why.encode())
            return subprocess.CompletedProcess(command, process.returncode, out, errors)


def memory_of(process: int) -> int:
    """The bytes that a process of the same user has in use, or 0 if nobody knows."""
    if sys.platform == "darwin":
        # A name with 16 bytes comes first, and the memory is the eighth number after it.
        usage = (ctypes.c_uint64 * 12)()
        return usage[9] if ctypes.CDLL(None).proc_pid_rusage(process, 0, usage) == 0 else 0
    try:
        with open(f"/proc/{process}/statm") as file:
            return int(file.read().split()[1]) * 4096
    except (OSError, IndexError):
        return 0
