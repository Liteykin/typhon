# Only on Unix: `SysLogHandler` needs sockets
"""Handlers that hand records to a queue or to the log of a system."""

import logging
import logging.handlers
import os
import queue
import socket
import sys
import tempfile

log = logging.getLogger("app")
log.setLevel(logging.DEBUG)
waiting: queue.Queue[logging.LogRecord] = queue.Queue(-1)
to_queue = logging.handlers.QueueHandler(waiting)
log.addHandler(to_queue)
log.info("first %d", len(sys.argv))
try:
    raise ValueError("bad")
except ValueError:
    log.exception("failed")
while not waiting.empty():
    record = waiting.get()
    print(record.name, record.levelname, record.msg.split("\n")[0] if isinstance(record.msg, str) else "", record.args)
    print(record.message == record.msg, logging.Formatter("%(levelname)s|%(message)s").format(record).count("\n"))
log.removeHandler(to_queue)

with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as server:
    server.bind(("127.0.0.1", 0))
    port: int = server.getsockname()[1]
    handler = logging.handlers.SysLogHandler(("127.0.0.1", port), logging.handlers.SysLogHandler.LOG_LOCAL3)
    handler.setFormatter(logging.Formatter("%(name)s: %(message)s"))
    log.addHandler(handler)
    log.warning("by net")
    print(server.recv(100), handler.unixsocket, handler.socktype == socket.SOCK_DGRAM)
    log.debug("ü")
    print(server.recv(100))
    handler.ident = "me "
    handler.append_nul = False
    log.critical("more")
    print(server.recv(100))
    log.removeHandler(handler)
    handler.close()

path = os.path.join(tempfile.mkdtemp(), "s")
early = logging.handlers.SysLogHandler(path, "daemon")
print(early.unixsocket, early.address == path)
with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as server:
    server.bind(path)
    log.addHandler(early)
    log.error("by file")
    print(server.recv(100))
print(early.encodePriority("mail", "err"), early.encodePriority(4, 2), early.mapPriority("INFO"), early.mapPriority("x"))
early.close()
print(logging.handlers.SYSLOG_UDP_PORT, logging.handlers.DEFAULT_TCP_LOGGING_PORT)
