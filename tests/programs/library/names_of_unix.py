# Only on Unix: Python on Windows has none of these names.
"""Processes that split in two, and other things of `os`, `posix` and `sys` for Unix."""

import os
import posix
import sys

try:
    os.ttyname(999)
except OSError as error:
    print(type(error).__name__, error)
r, w = os.pipe()
sys.stdout.flush()
child = os.fork()
if child == 0:
    os.close(r)
    os.write(w, b"from the child " + str(os.getppid() != 1).encode())
    os._exit(7)
os.close(w)
print(os.read(r, 100), os.read(r, 100))
pid, status = os.waitpid(child, 0)
print(pid == child, status, os.WIFEXITED(status), os.WEXITSTATUS(status), os.waitstatus_to_exitcode(status))
child = os.fork()
if child == 0:
    os.kill(os.getpid(), 9)
pid, status = os.wait()
print(pid == child, status, os.WIFSIGNALED(status), os.WTERMSIG(status), os.waitstatus_to_exitcode(status))
print(os.system("exit 3"), os.system("true"))
print(os.getuid() == os.geteuid(), os.getgid() == os.getegid())
print(os.umask(0o22), os.umask(0o22), os.uname(), os.uname().sysname, os.getpgid(0) == os.getpgrp())
try:
    os.nice(0)
except PermissionError:
    print("macOS refuses this if the priority is very low", file=sys.stderr)
print(repr(sys.abiflags))
print(posix.getpid() > 0, posix.getcwd() == posix.getcwd(), posix.O_RDONLY, posix.stat(".").st_mode > 0, posix.strerror(2))
sys.stdout.flush()
posix.write(1, b"done\n")
posix._exit(0)
