# Unix: tty
# Terminals that give a program every key at once.
from termios import BRKINT, CS8, CSIZE, ECHO, ECHOE, ECHOK, ECHONL, ICANON, ICRNL, IEXTEN, IGNBRK, IGNCR, IGNPAR, INLCR, INPCK, ISIG, ISTRIP, IXANY, IXOFF, IXON, NOFLSH, OPOST, PARENB, PARMRK, TCSAFLUSH, TOSTOP, VMIN, VTIME, tcgetattr, tcsetattr
from typing import Any
from io import TextIOWrapper

IFLAG = 0
OFLAG = 1
CFLAG = 2
LFLAG = 3
ISPEED = 4
OSPEED = 5
CC = 6

def _wait_for_one(mode: list[Any]) -> None:
    characters = list(mode[CC])
    characters[VMIN] = 1
    characters[VTIME] = 0
    mode[CC] = characters

def cfmakeraw(mode: list[Any]) -> None:
    ignored = IGNBRK | BRKINT | IGNPAR | PARMRK | INPCK | ISTRIP | INLCR | IGNCR | ICRNL | IXON | IXANY | IXOFF
    mode[IFLAG] = int(mode[IFLAG]) & ~ignored
    mode[OFLAG] = int(mode[OFLAG]) & ~OPOST
    mode[CFLAG] = int(mode[CFLAG]) & ~(PARENB | CSIZE) | CS8
    mode[LFLAG] = int(mode[LFLAG]) & ~(ECHO | ECHOE | ECHOK | ECHONL | ICANON | IEXTEN | ISIG | NOFLSH | TOSTOP)
    _wait_for_one(mode)

def cfmakecbreak(mode: list[Any]) -> None:
    mode[LFLAG] = int(mode[LFLAG]) & ~(ECHO | ICANON)
    _wait_for_one(mode)

def setraw(fd: int | TextIOWrapper, when: int = TCSAFLUSH) -> list[Any]:
    old = tcgetattr(fd)
    new = list(old)
    cfmakeraw(new)
    tcsetattr(fd, when, new)
    return old

def setcbreak(fd: int | TextIOWrapper, when: int = TCSAFLUSH) -> list[Any]:
    old = tcgetattr(fd)
    new = list(old)
    cfmakecbreak(new)
    tcsetattr(fd, when, new)
    return old
