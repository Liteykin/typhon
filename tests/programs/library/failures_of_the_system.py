# Only on Unix: the numbers of Windows for its failures are others.
"""Each number that the system gives for a failure has an exception of its own."""

import errno
import os
import signal
import subprocess
import tempfile
from collections.abc import Callable


def said(what: Callable[[], object]) -> None:
    try:
        print(what())
    except OSError as error:
        print(type(error).__name__, error.errno, error.strerror, error.args, error.args[0] in errno.errorcode)
        print("   ", str(error).replace(folder, "..."), isinstance(error, ConnectionError))


signal.signal(signal.SIGPIPE, signal.SIG_IGN)
with tempfile.TemporaryDirectory() as folder:
    file = os.path.join(folder, "file")
    with open(file, "w") as out:
        out.write("#!/bin/sh\n")
    said(lambda: os.open(file, os.O_CREAT | os.O_EXCL))
    said(lambda: os.open(os.path.join(file, "inside"), os.O_RDONLY))
    said(lambda: os.open(folder, os.O_WRONLY))
    said(lambda: os.open(os.path.join(folder, "none"), os.O_RDONLY))
    said(lambda: subprocess.run([file]))
    said(lambda: subprocess.run([os.path.join(file, "inside")]))
    said(lambda: subprocess.run([os.path.join(folder, "none")]))
    said(lambda: subprocess.run(["true"], cwd=file))
    number = os.open(folder, os.O_RDONLY)
    said(lambda: os.read(number, 5))
    os.close(number)
    said(lambda: os.read(number, 5))
    said(lambda: os.lseek(number, 0, 0))
    said(lambda: os.ftruncate(number, 0))

reads, writes = os.pipe()
said(lambda: os.lseek(reads, 0, os.SEEK_SET))
os.set_blocking(reads, False)
said(lambda: os.read(reads, 1))
os.close(reads)
said(lambda: os.write(writes, b"nobody reads this"))
os.close(writes)
said(lambda: os.waitpid(-1, 0))
said(lambda: os.waitpid(os.getpid(), os.WNOHANG))
said(lambda: os.kill(2**30, 0))
said(lambda: os.dup(-1))
said(lambda: os.setpgid(2**30, 0))
said(lambda: os.getsid(2**30))
