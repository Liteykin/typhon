# Unix: termios
# macOS: ALTWERASE B14400 B28800 B7200 B76800 CCAR_OFLOW CCTS_OFLOW CDSR_OFLOW CDTR_IFLOW CIGNORE CRTS_IFLOW MDMBUF NL2 NL3 NOKERNINFO ONOEOT OXTABS TCSASOFT TIOCGSIZE TIOCSSIZE VDSUSP VSTATUS
# What a terminal does with what somebody types, and how it shows text. The numbers are those of the system.
import sys
from builtins.system import LastFailure, SystemRecord, SystemText, _call, _number_of_file
from typing import Any
from io import TextIOWrapper

_IS_MAC = sys.platform == "darwin"

ALTWERASE = 512
B14400 = 14400
B28800 = 28800
B7200 = 7200
B76800 = 76800
CCAR_OFLOW = 1048576
CCTS_OFLOW = 65536
CDSR_OFLOW = 524288
CDSUSP = 25
CDTR_IFLOW = 262144
CEOF = 4
CEOL = 255 if _IS_MAC else 0
CEOT = 4
CERASE = 127
CFLUSH = 15
CIGNORE = 1
CINTR = 3
CKILL = 21
CLNEXT = 22
CQUIT = 28
CRPRNT = 18
CRTS_IFLOW = 131072
CSTART = 17
CSTOP = 19
CSUSP = 26
CWERASE = 23
MDMBUF = 1048576
NL2 = 512
NL3 = 768
NOKERNINFO = 33554432
ONOEOT = 8
OXTABS = 4
TCSASOFT = 16
TIOCGSIZE = 1074295912
TIOCSSIZE = 2148037735
VDSUSP = 11
VSTATUS = 18
B0 = 0
B110 = 110 if _IS_MAC else 3
B115200 = 115200 if _IS_MAC else 4098
B1200 = 1200 if _IS_MAC else 9
B134 = 134 if _IS_MAC else 4
B150 = 150 if _IS_MAC else 5
B1800 = 1800 if _IS_MAC else 10
B19200 = 19200 if _IS_MAC else 14
B200 = 200 if _IS_MAC else 6
B230400 = 230400 if _IS_MAC else 4099
B2400 = 2400 if _IS_MAC else 11
B300 = 300 if _IS_MAC else 7
B38400 = 38400 if _IS_MAC else 15
B4800 = 4800 if _IS_MAC else 12
B50 = 50 if _IS_MAC else 1
B57600 = 57600 if _IS_MAC else 4097
B600 = 600 if _IS_MAC else 8
B75 = 75 if _IS_MAC else 2
B9600 = 9600 if _IS_MAC else 13
BRKINT = 2
BS0 = 0
BS1 = 32768 if _IS_MAC else 8192
BSDLY = 32768 if _IS_MAC else 8192
CLOCAL = 32768 if _IS_MAC else 2048
CR0 = 0
CR1 = 4096 if _IS_MAC else 512
CR2 = 8192 if _IS_MAC else 1024
CR3 = 12288 if _IS_MAC else 1536
CRDLY = 12288 if _IS_MAC else 1536
CREAD = 2048 if _IS_MAC else 128
CRTSCTS = 196608 if _IS_MAC else 0x80000000
CS5 = 0
CS6 = 256 if _IS_MAC else 16
CS7 = 512 if _IS_MAC else 32
CS8 = 768 if _IS_MAC else 48
CSIZE = 768 if _IS_MAC else 48
CSTOPB = 1024 if _IS_MAC else 64
ECHO = 8
ECHOCTL = 64 if _IS_MAC else 512
ECHOE = 2 if _IS_MAC else 16
ECHOK = 4 if _IS_MAC else 32
ECHOKE = 1 if _IS_MAC else 2048
ECHONL = 16 if _IS_MAC else 64
ECHOPRT = 32 if _IS_MAC else 1024
EXTA = 19200 if _IS_MAC else 14
EXTB = 38400 if _IS_MAC else 15
EXTPROC = 2048 if _IS_MAC else 65536
FF0 = 0
FF1 = 16384 if _IS_MAC else 32768
FFDLY = 16384 if _IS_MAC else 32768
FIOASYNC = 0x8004667D if _IS_MAC else 21586
FIOCLEX = 0x20006601 if _IS_MAC else 21585
FIONBIO = 0x8004667E if _IS_MAC else 21537
FIONCLEX = 0x20006602 if _IS_MAC else 21584
FIONREAD = 0x4004667F if _IS_MAC else 21531
FLUSHO = 0x800000 if _IS_MAC else 4096
HUPCL = 16384 if _IS_MAC else 1024
ICANON = 256 if _IS_MAC else 2
ICRNL = 256
IEXTEN = 1024 if _IS_MAC else 32768
IGNBRK = 1
IGNCR = 128
IGNPAR = 4
IMAXBEL = 8192
INLCR = 64
INPCK = 16
ISIG = 128 if _IS_MAC else 1
ISTRIP = 32
IUTF8 = 16384
IXANY = 2048
IXOFF = 1024 if _IS_MAC else 4096
IXON = 512 if _IS_MAC else 1024
NCCS = 20 if _IS_MAC else 32
NL0 = 0
NL1 = 256
NLDLY = 768 if _IS_MAC else 256
NOFLSH = 0x80000000 if _IS_MAC else 128
OCRNL = 16 if _IS_MAC else 8
OFDEL = 131072 if _IS_MAC else 128
OFILL = 128 if _IS_MAC else 64
ONLCR = 2 if _IS_MAC else 4
ONLRET = 64 if _IS_MAC else 32
ONOCR = 32 if _IS_MAC else 16
OPOST = 1
PARENB = 4096 if _IS_MAC else 256
PARMRK = 8
PARODD = 8192 if _IS_MAC else 512
PENDIN = 0x20000000 if _IS_MAC else 16384
TAB0 = 0
TAB1 = 1024 if _IS_MAC else 2048
TAB2 = 2048 if _IS_MAC else 4096
TAB3 = 4 if _IS_MAC else 6144
TABDLY = 3076 if _IS_MAC else 6144
TCIFLUSH = 1 if _IS_MAC else 0
TCIOFF = 3 if _IS_MAC else 2
TCIOFLUSH = 3 if _IS_MAC else 2
TCION = 4 if _IS_MAC else 3
TCOFLUSH = 2 if _IS_MAC else 1
TCOOFF = 1 if _IS_MAC else 0
TCOON = 2 if _IS_MAC else 1
TCSADRAIN = 1
TCSAFLUSH = 2
TCSANOW = 0
TIOCCONS = 0x80047462 if _IS_MAC else 21533
TIOCEXCL = 0x2000740D if _IS_MAC else 21516
TIOCGETD = 0x4004741A if _IS_MAC else 21540
TIOCGPGRP = 0x40047477 if _IS_MAC else 21519
TIOCGWINSZ = 0x40087468 if _IS_MAC else 21523
TIOCMBIC = 0x8004746B if _IS_MAC else 21527
TIOCMBIS = 0x8004746C if _IS_MAC else 21526
TIOCMGET = 0x4004746A if _IS_MAC else 21525
TIOCMSET = 0x8004746D if _IS_MAC else 21528
TIOCM_CAR = 64
TIOCM_CD = 64
TIOCM_CTS = 32
TIOCM_DSR = 256
TIOCM_DTR = 2
TIOCM_LE = 1
TIOCM_RI = 128
TIOCM_RNG = 128
TIOCM_RTS = 4
TIOCM_SR = 16
TIOCM_ST = 8
TIOCNOTTY = 0x20007471 if _IS_MAC else 21538
TIOCNXCL = 0x2000740E if _IS_MAC else 21517
TIOCOUTQ = 0x40047473 if _IS_MAC else 21521
TIOCPKT = 0x80047470 if _IS_MAC else 21536
TIOCPKT_DATA = 0
TIOCPKT_DOSTOP = 32
TIOCPKT_FLUSHREAD = 1
TIOCPKT_FLUSHWRITE = 2
TIOCPKT_NOSTOP = 16
TIOCPKT_START = 8
TIOCPKT_STOP = 4
TIOCSCTTY = 0x20007461 if _IS_MAC else 21518
TIOCSETD = 0x8004741B if _IS_MAC else 21539
TIOCSPGRP = 0x80047476 if _IS_MAC else 21520
TIOCSTI = 0x80017472 if _IS_MAC else 21522
TIOCSWINSZ = 0x80087467 if _IS_MAC else 21524
TOSTOP = 0x400000 if _IS_MAC else 256
VDISCARD = 15 if _IS_MAC else 13
VEOF = 0 if _IS_MAC else 4
VEOL = 1 if _IS_MAC else 11
VEOL2 = 2 if _IS_MAC else 16
VERASE = 3 if _IS_MAC else 2
VINTR = 8 if _IS_MAC else 0
VKILL = 5 if _IS_MAC else 3
VLNEXT = 14 if _IS_MAC else 15
VMIN = 16 if _IS_MAC else 6
VQUIT = 9 if _IS_MAC else 1
VREPRINT = 6 if _IS_MAC else 12
VSTART = 12 if _IS_MAC else 8
VSTOP = 13 if _IS_MAC else 9
VSUSP = 10
VT0 = 0
VT1 = 65536 if _IS_MAC else 16384
VTDLY = 65536 if _IS_MAC else 16384
VTIME = 17 if _IS_MAC else 5
VWERASE = 4 if _IS_MAC else 14

class error(Exception):
    def __init__(self, number: int, text: str) -> None:
        super().__init__(number, text)
        self.args = (number, text)

    def __str__(self) -> str:
        return f"({self.args[0]}, {self.args[1]!r})"

def _wrong() -> error:
    number = LastFailure()
    return error(number, SystemText(0, number))

def _record(what: int, fd: int, when: int, data: bytes) -> bytes:
    found = SystemRecord(what, fd, when, data)
    if not found:
        raise _wrong()
    return found

def _done(what: int, fd: int, other: int) -> None:
    try:
        _call(what, fd, other)
    except OSError:
        raise _wrong() from None

# How many bytes each flag has, and where the special characters and the speeds start.
_SIZE = 8 if _IS_MAC else 4
_CHARACTERS = 32 if _IS_MAC else 17
_SPEEDS = 56 if _IS_MAC else 52

def tcgetattr(fd: int | TextIOWrapper, /) -> list[Any]:
    data = _record(0, _number_of_file(fd), 0, b"")
    flags = [int.from_bytes(data[at:at + _SIZE], "little") for at in range(0, 4 * _SIZE, _SIZE)]
    speeds = [int.from_bytes(data[at:at + _SIZE], "little") for at in (_SPEEDS, _SPEEDS + _SIZE)]
    characters: list[Any] = [data[at:at + 1] for at in range(_CHARACTERS, _CHARACTERS + NCCS)]
    if not flags[3] & ICANON:
        characters[VMIN] = data[_CHARACTERS + VMIN]
        characters[VTIME] = data[_CHARACTERS + VTIME]
    return [flags[0], flags[1], flags[2], flags[3], speeds[0], speeds[1], characters]

def tcsetattr(fd: int | TextIOWrapper, when: int, attributes: list[Any], /) -> None:
    if len(attributes) != 7:
        raise TypeError("tcsetattr, arg 3: must be 7 element list")
    data = bytearray(_record(0, _number_of_file(fd), 0, b""))
    places = [0, _SIZE, 2 * _SIZE, 3 * _SIZE, _SPEEDS, _SPEEDS + _SIZE]
    for place, value in zip(places, attributes):
        data[place:place + _SIZE] = int(value).to_bytes(_SIZE, "little")
    characters = attributes[6]
    if not isinstance(characters, list) or len(characters) != NCCS:
        raise TypeError(f"tcsetattr: attributes[6] must be {NCCS} element list")
    for place, value in enumerate(characters):
        if isinstance(value, bytes) and len(value) == 1:
            data[_CHARACTERS + place] = value[0]
        elif isinstance(value, int):
            data[_CHARACTERS + place] = int(value)
        else:
            raise TypeError("tcsetattr: elements of attributes must be characters or integers")
    _record(1, _number_of_file(fd), when, bytes(data))

def tcgetwinsize(fd: int | TextIOWrapper, /) -> tuple[int, int]:
    data = _record(5, _number_of_file(fd), TIOCGWINSZ, b"")
    return int.from_bytes(data[:2], "little"), int.from_bytes(data[2:4], "little")

def tcsetwinsize(fd: int | TextIOWrapper, winsize: tuple[int, int], /) -> None:
    data = _record(5, _number_of_file(fd), TIOCGWINSZ, b"")[4:8]
    _record(5, _number_of_file(fd), TIOCSWINSZ, winsize[0].to_bytes(2, "little") + winsize[1].to_bytes(2, "little") + data)

def tcsendbreak(fd: int | TextIOWrapper, duration: int, /) -> None:
    _done(26, _number_of_file(fd), duration)

def tcdrain(fd: int | TextIOWrapper, /) -> None:
    _done(27, _number_of_file(fd), 0)

def tcflush(fd: int | TextIOWrapper, queue: int, /) -> None:
    _done(28, _number_of_file(fd), queue)

def tcflow(fd: int | TextIOWrapper, action: int, /) -> None:
    _done(29, _number_of_file(fd), action)
