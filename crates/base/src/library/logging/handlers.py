# Later: BaseRotatingHandler.namer BaseRotatingHandler.rotator DatagramHandler HTTPHandler NTEventLogHandler QueueListener SMTPHandler SocketHandler
import os
import time
from copy import copy
from logging import ERROR, FileHandler, Handler, LogRecord
from socket import AF_UNIX, getaddrinfo, socket
from typing import Protocol

def RefuseLater(allowed: bool, text: str) -> None: ...
def TimeText(format: str, seconds: int, is_local: int) -> str: ...

DEFAULT_TCP_LOGGING_PORT = 9020
DEFAULT_UDP_LOGGING_PORT = 9021
DEFAULT_HTTP_LOGGING_PORT = 9022
DEFAULT_SOAP_LOGGING_PORT = 9023
SYSLOG_UDP_PORT = 514
SYSLOG_TCP_PORT = 514

class BaseRotatingHandler(FileHandler):
    def emit(self, record: LogRecord) -> None:
        try:
            if self.shouldRollover(record):
                self.doRollover()
            super().emit(record)
        except Exception:
            self.handleError(record)

    def shouldRollover(self, record: LogRecord) -> bool:
        return False

    def doRollover(self) -> None:
        pass

    def rotation_filename(self, default_name: str) -> str:
        return default_name

    def rotate(self, source: str, dest: str) -> None:
        if os.path.exists(source):
            os.rename(source, dest)

    def _close_file(self) -> None:
        out = self._out
        if out is not None:
            out.close()
            self._out = None

class RotatingFileHandler(BaseRotatingHandler):
    def __init__(
        self, filename: str, mode: str = "a", maxBytes: int = 0, backupCount: int = 0, encoding: str | None = None,
        delay: bool = False, errors: str | None = None,
    ) -> None:
        super().__init__(filename, "a" if maxBytes > 0 else mode, encoding, delay, errors)
        self.maxBytes = maxBytes
        self.backupCount = backupCount

    def doRollover(self) -> None:
        self._close_file()
        base = self.baseFilename
        if self.backupCount > 0:
            for number in range(self.backupCount - 1, 0, -1):
                source = self.rotation_filename(f"{base}.{number}")
                target = self.rotation_filename(f"{base}.{number + 1}")
                if os.path.exists(source):
                    if os.path.exists(target):
                        os.remove(target)
                    os.rename(source, target)
            target = self.rotation_filename(base + ".1")
            if os.path.exists(target):
                os.remove(target)
            self.rotate(base, target)
        if not self.delay:
            self._out = self._open()

    def shouldRollover(self, record: LogRecord) -> bool:
        if self._out is None:
            self._out = self._open()
        out = self._out
        if self.maxBytes <= 0 or out is None:
            return False
        place = out.seek(0, 2)
        if place == 0 or place + len(f"{self.format(record)}\n".encode()) < self.maxBytes:
            return False
        return not os.path.exists(self.baseFilename) or os.path.isfile(self.baseFilename)

class TimedRotatingFileHandler(BaseRotatingHandler):
    def __init__(
        self, filename: str, when: str = "h", interval: int = 1, backupCount: int = 0, encoding: str | None = None,
        delay: bool = False, utc: bool = False, atTime: object = None, errors: str | None = None,
    ) -> None:
        RefuseLater(atTime is None, "`atTime` is not supported yet")
        super().__init__(filename, "a", encoding, delay, errors)
        self.when: str = when.upper()
        self.backupCount = backupCount
        self.utc = utc
        self.dayOfWeek = 0
        seconds, suffix = 86400, "%Y-%m-%d"
        if self.when == "S":
            seconds, suffix = 1, "%Y-%m-%d_%H-%M-%S"
        elif self.when == "M":
            seconds, suffix = 60, "%Y-%m-%d_%H-%M"
        elif self.when == "H":
            seconds, suffix = 3600, "%Y-%m-%d_%H"
        elif self.when.startswith("W"):
            seconds = 604800
            if len(self.when) != 2:
                raise ValueError(f"You must specify a day for weekly rollover from 0 to 6 (0 is Monday): {self.when}")
            if self.when[1] < "0" or self.when[1] > "6":
                raise ValueError(f"Invalid day specified for weekly rollover: {self.when}")
            self.dayOfWeek = int(self.when[1])
        elif self.when not in ("D", "MIDNIGHT"):
            raise ValueError(f"Invalid rollover interval specified: {self.when}")
        self.interval: int = seconds * interval
        self.suffix: str = suffix
        self.rolloverAt = 0
        path = self.baseFilename
        start = int(os.stat(path).st_mtime) if os.path.exists(path) else int(time.time())
        self.rolloverAt = self.computeRollover(start)

    # What a clock on the wall shows, in seconds that ignore where it hangs.
    def _offset(self, now: int) -> int:
        if self.utc:
            return 0
        text = TimeText("%z", now, 1)
        size = int(text[1:3]) * 3600 + int(text[3:5]) * 60
        return -size if text[0] == "-" else size

    def computeRollover(self, currentTime: int) -> int:
        if self.when != "MIDNIGHT" and not self.when.startswith("W"):
            return currentTime + self.interval
        offset = self._offset(currentTime)
        wall = currentTime + offset
        result = currentTime + 86400 - wall % 86400
        if self.when.startswith("W"):
            # The first day of all was a Thursday.
            today = (wall // 86400 + 3) % 7
            result += (self.dayOfWeek - today) % 7 * 86400
            result += self.interval - 604800
        else:
            result += self.interval - 86400
        return result + offset - self._offset(result)

    def shouldRollover(self, record: LogRecord) -> bool:
        now = int(time.time())
        if now < self.rolloverAt:
            return False
        if os.path.exists(self.baseFilename) and not os.path.isfile(self.baseFilename):
            self.rolloverAt = self.computeRollover(now)
            return False
        return True

    def getFilesToDelete(self) -> list[str]:
        folder, base = os.path.split(self.baseFilename)
        size = len(TimeText(self.suffix, 0, 0))
        found: list[str] = []
        for name in os.listdir(folder):
            rest = name[len(base) + 1:]
            if name.startswith(base + ".") and rest[:4].isdigit() and rest[4:5] == "-" and len(rest) == size:
                found.append(os.path.join(folder, name))
        found.sort()
        return found[:max(len(found) - self.backupCount, 0)]

    def doRollover(self) -> None:
        now = int(time.time())
        start = self.rolloverAt - self.interval
        start += 0 if self.utc else self._offset(now) - self._offset(start)
        target = self.rotation_filename(f"{self.baseFilename}.{TimeText(self.suffix, start, int(not self.utc))}")
        if os.path.exists(target):
            return
        self._close_file()
        self.rotate(self.baseFilename, target)
        if self.backupCount > 0:
            for path in self.getFilesToDelete():
                os.remove(path)
        if not self.delay:
            self._out = self._open()
        self.rolloverAt = self.computeRollover(now)

# Opens the file again if somebody moved it.
class WatchedFileHandler(FileHandler):
    def __init__(
        self, filename: str, mode: str = "a", encoding: str | None = None, delay: bool = False,
        errors: str | None = None,
    ) -> None:
        super().__init__(filename, mode, encoding, delay, errors)
        self._which: tuple[int, int] | None = None
        self._look()

    def _look(self) -> None:
        self._which = None
        if self._out is not None:
            found = os.stat(self.baseFilename)
            self._which = found.st_dev, found.st_ino

    def reopenIfNeeded(self) -> None:
        if self._which is None:
            return
        try:
            found = os.stat(self.baseFilename)
            is_same = (found.st_dev, found.st_ino) == self._which
        except FileNotFoundError:
            is_same = False
        out = self._out
        if not is_same and out is not None:
            out.close()
            self._out = self._open()
            self._look()

    def emit(self, record: LogRecord) -> None:
        self.reopenIfNeeded()
        super().emit(record)
        if self._which is None:
            self._look()

class BufferingHandler(Handler):
    def __init__(self, capacity: int) -> None:
        super().__init__()
        self.capacity = capacity
        self.buffer: list[LogRecord] = []

    def shouldFlush(self, record: LogRecord) -> bool:
        return len(self.buffer) >= self.capacity

    def emit(self, record: LogRecord) -> None:
        self.buffer.append(record)
        if self.shouldFlush(record):
            self.flush()

    def flush(self) -> None:
        self.buffer.clear()

    def close(self) -> None:
        self.flush()
        super().close()

class MemoryHandler(BufferingHandler):
    def __init__(
        self, capacity: int, flushLevel: int = ERROR, target: Handler | None = None, flushOnClose: bool = True
    ) -> None:
        super().__init__(capacity)
        self.flushLevel = flushLevel
        self.target: Handler | None = target
        self.flushOnClose = flushOnClose

    def shouldFlush(self, record: LogRecord) -> bool:
        return len(self.buffer) >= self.capacity or record.levelno >= self.flushLevel

    def setTarget(self, target: Handler | None) -> None:
        self.target = target

    def flush(self) -> None:
        target = self.target
        if target is not None:
            for record in self.buffer:
                target.handle(record)
            self.buffer.clear()

    def close(self) -> None:
        if self.flushOnClose:
            self.flush()
        self.target = None
        self._is_open = False

# Any queue of a program.
class _Queue(Protocol):
    def put_nowait(self, item: LogRecord) -> None: ...

class QueueHandler(Handler):
    def __init__(self, queue: _Queue) -> None:
        super().__init__()
        self.queue = queue

    def enqueue(self, record: LogRecord) -> None:
        self.queue.put_nowait(record)

    # Another handler can have the same record, so this changes a copy.
    def prepare(self, record: LogRecord) -> LogRecord:
        text = self.format(record)
        record = copy(record)
        record.message = text
        record.msg = text
        record.args = None
        record._error = None
        record.exc_text = None
        return record

    def emit(self, record: LogRecord) -> None:
        try:
            self.enqueue(self.prepare(record))
        except Exception:
            self.handleError(record)

# The numbers of the two kinds of sockets.
_STREAM = 1
_DATAGRAMS = 2

class SysLogHandler(Handler):
    LOG_EMERG = 0
    LOG_ALERT = 1
    LOG_CRIT = 2
    LOG_ERR = 3
    LOG_WARNING = 4
    LOG_NOTICE = 5
    LOG_INFO = 6
    LOG_DEBUG = 7
    LOG_KERN = 0
    LOG_USER = 1
    LOG_MAIL = 2
    LOG_DAEMON = 3
    LOG_AUTH = 4
    LOG_SYSLOG = 5
    LOG_LPR = 6
    LOG_NEWS = 7
    LOG_UUCP = 8
    LOG_CRON = 9
    LOG_AUTHPRIV = 10
    LOG_FTP = 11
    LOG_NTP = 12
    LOG_SECURITY = 13
    LOG_CONSOLE = 14
    LOG_SOLCRON = 15
    LOG_LOCAL0 = 16
    LOG_LOCAL1 = 17
    LOG_LOCAL2 = 18
    LOG_LOCAL3 = 19
    LOG_LOCAL4 = 20
    LOG_LOCAL5 = 21
    LOG_LOCAL6 = 22
    LOG_LOCAL7 = 23
    priority_names = {
        "alert": 1, "crit": 2, "critical": 2, "debug": 7, "emerg": 0, "err": 3, "error": 3, "info": 6, "notice": 5,
        "panic": 0, "warn": 4, "warning": 4,
    }
    facility_names = {
        "auth": 4, "authpriv": 10, "console": 14, "cron": 9, "daemon": 3, "ftp": 11, "kern": 0, "lpr": 6, "mail": 2,
        "news": 7, "ntp": 12, "security": 13, "solaris-cron": 15, "syslog": 5, "user": 1, "uucp": 8, "local0": 16,
        "local1": 17, "local2": 18, "local3": 19, "local4": 20, "local5": 21, "local6": 22, "local7": 23,
    }
    priority_map = {"DEBUG": "debug", "INFO": "info", "WARNING": "warning", "ERROR": "error", "CRITICAL": "critical"}
    ident: str = ""
    append_nul: bool = True

    def __init__(
        self, address: str | tuple[str, int] = ("localhost", 514), facility: int | str = 1,
        socktype: int | None = None, timeout: float | None = None,
    ) -> None:
        super().__init__()
        self.address = address
        self.facility = facility
        self.socktype = socktype
        self.timeout = timeout
        self.socket: socket | None = None
        self.unixsocket = isinstance(address, str)
        self.createSocket()

    def _connect_unixsocket(self, address: str) -> None:
        for kind in [_DATAGRAMS, _STREAM] if self.socktype is None else [self.socktype]:
            connection = socket(AF_UNIX, kind)
            try:
                connection.connect(address)
                self.socktype = kind
                self.socket = connection
                return
            except OSError:
                connection.close()
                if self.socktype is not None or kind == _STREAM:
                    raise

    def createSocket(self) -> None:
        address = self.address
        if isinstance(address, str):
            try:
                self._connect_unixsocket(address)
            except OSError:
                # Whoever listens there may start later.
                pass
            return
        last: OSError | None = None
        kind = _DATAGRAMS if self.socktype is None else self.socktype
        for family, its_kind, protocol, _, place in getaddrinfo(address[0], address[1], 0, kind):
            try:
                connection = socket(family, its_kind, protocol)
                if self.timeout:
                    connection.settimeout(self.timeout)
                if its_kind == _STREAM:
                    connection.connect(place)
                self.socket = connection
                self.socktype = int(its_kind)
                return
            except OSError as error:
                last = error
        if last is not None:
            raise last

    def encodePriority(self, facility: int | str, priority: int | str) -> int:
        if isinstance(facility, str):
            facility = self.facility_names[facility]
        if isinstance(priority, str):
            priority = self.priority_names[priority]
        return facility << 3 | priority

    def mapPriority(self, levelName: str) -> str:
        return self.priority_map.get(levelName, "warning")

    def close(self) -> None:
        connection = self.socket
        if connection is not None:
            self.socket = None
            connection.close()
        super().close()

    def emit(self, record: LogRecord) -> None:
        try:
            text = self.ident + self.format(record)
            if self.append_nul:
                text += "\0"
            priority = self.encodePriority(self.facility, self.mapPriority(record.levelname))
            data = f"<{priority}>".encode() + text.encode()
            if self.socket is None:
                self.createSocket()
            address, connection = self.address, self.socket
            if connection is None:
                raise AttributeError("'NoneType' object has no attribute 'send'")
            if isinstance(address, str):
                try:
                    connection.send(data)
                except OSError:
                    connection.close()
                    self._connect_unixsocket(address)
                    if self.socket is not None:
                        self.socket.send(data)
            elif self.socktype == _DATAGRAMS:
                connection.sendto(data, address)
            else:
                connection.sendall(data)
        except Exception:
            self.handleError(record)
