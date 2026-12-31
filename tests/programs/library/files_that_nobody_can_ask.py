# Only on Unix: it uses `fcntl`, `resource` and `termios`.
"""Numbers of files that can't be right, and more of them than the system takes at once."""

import fcntl
import resource
import select
import termios
from collections.abc import Callable


def said(ask: Callable[[], object]) -> None:
    try:
        print(ask())
    except (ValueError, OSError) as error:
        print(type(error).__name__, error)


said(lambda: fcntl.fcntl(-1, fcntl.F_GETFD))
said(lambda: termios.tcgetattr(-1))
said(lambda: select.select([-5], [], [], 0))
hard = resource.getrlimit(resource.RLIMIT_NOFILE)[1]
resource.setrlimit(resource.RLIMIT_NOFILE, (64, hard))
many = select.poll()
for number in range(100):
    many.register(number, select.POLLIN)
said(lambda: many.poll(0))
