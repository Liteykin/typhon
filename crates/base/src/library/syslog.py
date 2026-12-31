# Unix: syslog
# The log that the system keeps for all programs.
import sys
def SystemLog(what: int, first: int, second: int, text: str) -> int: ...
def SysPlatform() -> str: ...

LOG_EMERG = 0
LOG_ALERT = 1
LOG_CRIT = 2
LOG_ERR = 3
LOG_WARNING = 4
LOG_NOTICE = 5
LOG_INFO = 6
LOG_DEBUG = 7
LOG_KERN = 0
LOG_USER = 8
LOG_MAIL = 16
LOG_DAEMON = 24
LOG_AUTH = 32
LOG_SYSLOG = 40
LOG_LPR = 48
LOG_NEWS = 56
LOG_UUCP = 64
LOG_CRON = 72
LOG_AUTHPRIV = 80
LOG_FTP = 88
LOG_LOCAL0 = 128
LOG_LOCAL1 = 136
LOG_LOCAL2 = 144
LOG_LOCAL3 = 152
LOG_LOCAL4 = 160
LOG_LOCAL5 = 168
LOG_LOCAL6 = 176
LOG_LOCAL7 = 184
LOG_PID = 1
LOG_CONS = 2
LOG_ODELAY = 4
LOG_NDELAY = 8
LOG_NOWAIT = 16
LOG_PERROR = 32
# Only macOS has these.
LOG_NETINFO = 96
LOG_REMOTEAUTH = 104
LOG_INSTALL = 112
LOG_RAS = 120
LOG_LAUNCHD = 192

_is_open: list[bool] = [False]

def _checked(text: str) -> str:
    if "\0" in text:
        raise ValueError("embedded null character")
    return text

def openlog(ident: str | None = None, logoption: int = 0, facility: int = LOG_USER) -> None:
    if ident is None:
        # Without a name, it is the one of the program.
        first = sys.argv[0] if sys.argv else ""
        ident = first[first.rfind("/") + 1:] or first
    SystemLog(0, logoption, facility, ident.partition("\0")[0])
    _is_open[0] = True

def syslog(priority: int, message: str, /) -> None:
    text = _checked(message)
    if not _is_open[0]:
        openlog()
    SystemLog(1, priority, 0, text)

def syslog(message: str, /) -> None:
    syslog(LOG_INFO, message)

def closelog() -> None:
    if _is_open[0]:
        SystemLog(2, 0, 0, "")
        _is_open[0] = False

def setlogmask(maskpri: int, /) -> int:
    return SystemLog(3, maskpri, 0, "")

def LOG_MASK(pri: int, /) -> int:
    return 1 << (pri & 31)

def LOG_UPTO(pri: int, /) -> int:
    return (1 << (pri + 1 & 31)) - 1
