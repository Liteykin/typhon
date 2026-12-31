# What `logging.handlers` has only on Unix.
from socket import AF_UNIX, getaddrinfo, socket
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
