# Later: getpass(echo_char) fallback_getpass unix_getpass win_getpass
# Asks for a password without showing it.
import os
import sys
import termios
from io import TextIOWrapper
from pwd import getpwuid
from warnings import _show_from

class GetPassWarning(UserWarning): pass

def getuser() -> str:
    for name in ("LOGNAME", "USER", "LNAME", "USERNAME"):
        user = os.environ.get(name)
        if user:
            return user
    try:
        return getpwuid(os.getuid()).pw_name
    except KeyError as error:
        raise OSError("No username set in the environment") from error

def getpass(prompt: str = "Password: ", stream: TextIOWrapper | None = None) -> str:
    try:
        terminal = os.open("/dev/tty", os.O_RDWR | os.O_NOCTTY)
    except OSError:
        return _from_input(prompt, stream)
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

# There is no terminal of its own, so the password comes from the usual input.
def _from_input(prompt: str, stream: TextIOWrapper | None) -> str:
    out = sys.stderr if stream is None else stream
    if sys.stdin.isatty():
        return _without_echo(sys.stdin.fileno(), prompt, out)
    _show_from(GetPassWarning("Can not control echo on the terminal."), "getpass.py")
    print("Warning: Password input may be echoed.", file=out)
    out.write(prompt)
    out.flush()
    line = sys.stdin.readline()
    if not line:
        raise EOFError
    out.write("\n")
    return line.removesuffix("\n")
