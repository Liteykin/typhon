# Later: getpass(echo_char) fallback_getpass unix_getpass win_getpass
# Asks for a password without showing it.
import os
import sys
from builtins.accounts import _own_name, _password
from io import TextIOWrapper
from warnings import _show_from

class GetPassWarning(UserWarning): pass

def getuser() -> str:
    for name in ("LOGNAME", "USER", "LNAME", "USERNAME"):
        user = os.environ.get(name)
        if user:
            return user
    try:
        return _own_name()
    except (ImportError, KeyError) as error:
        raise OSError("No username set in the environment") from error

def getpass(prompt: str = "Password: ", stream: TextIOWrapper | None = None) -> str:
    found = _password(prompt, stream)
    return _from_input(prompt, stream or sys.stderr) if found is None else found

# There is no terminal, so the password comes from the usual input.
def _from_input(prompt: str, out: TextIOWrapper) -> str:
    _show_from(GetPassWarning("Can not control echo on the terminal."), "getpass.py")
    print("Warning: Password input may be echoed.", file=out)
    out.write(prompt)
    out.flush()
    line = sys.stdin.readline()
    if not line:
        raise EOFError
    out.write("\n")
    return line.removesuffix("\n")
