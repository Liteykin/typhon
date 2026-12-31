# The users and groups of this computer, and how one of them types a password.
import grp
import os
import pwd
import sys
import termios
from io import TextIOWrapper

def _own_number() -> int | None:
    return os.getuid()

def _own_name() -> str:
    return pwd.getpwuid(os.getuid()).pw_name

def _name_of_user(number: int) -> str:
    try:
        return pwd.getpwuid(number).pw_name
    except KeyError:
        return ""

def _name_of_group(number: int) -> str:
    try:
        return grp.getgrgid(number).gr_name
    except KeyError:
        return ""

# Only the administrator can give a file to somebody else.
def _gives_files() -> bool:
    return os.geteuid() == 0

# Gives a file to those with these names if there are any, or else to those with these numbers.
def _give(path: str, user: str, group: str, owner: tuple[int, int]) -> None:
    uid, gid = owner
    try:
        if group:
            gid = grp.getgrnam(group).gr_gid
    except KeyError:
        pass
    try:
        if user:
            uid = pwd.getpwnam(user).pw_uid
    except KeyError:
        pass
    os.lchown(path, uid, gid)

# What somebody types at the terminal, without showing it. Without a terminal it is nothing.
def _password(prompt: str, stream: TextIOWrapper | None) -> str | None:
    try:
        terminal = os.open("/dev/tty", os.O_RDWR | os.O_NOCTTY)
    except OSError:
        return _without_echo(sys.stdin.fileno(), prompt, stream or sys.stderr) if sys.stdin.isatty() else None
    try:
        return _without_echo(terminal, prompt, stream)
    finally:
        os.close(terminal)

def _say(terminal: int, stream: TextIOWrapper | None, text: str) -> None:
    if stream is None:
        os.write(terminal, text.encode())
    else:
        stream.write(text)
        stream.flush()

def _line(terminal: int) -> str:
    data = b""
    while not data.endswith(b"\n") and (part := os.read(terminal, 4096)):
        data += part
    if not data:
        raise EOFError
    return data.decode().removesuffix("\n")

def _without_echo(terminal: int, prompt: str, stream: TextIOWrapper | None) -> str:
    old = termios.tcgetattr(terminal)
    new = termios.tcgetattr(terminal)
    new[3] = int(new[3]) & ~termios.ECHO
    try:
        termios.tcsetattr(terminal, termios.TCSAFLUSH, new)
        _say(terminal, stream, prompt)
        found = _line(terminal)
    finally:
        termios.tcsetattr(terminal, termios.TCSAFLUSH, old)
    _say(terminal, stream, "\n")
    return found
