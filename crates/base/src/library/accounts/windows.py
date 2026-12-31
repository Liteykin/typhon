# Python doesn't know the users and groups of Windows, only how one of them types a password.
from io import TextIOWrapper
from msvcrt import getwch, putwch

def _own_number() -> int | None:
    return None

def _own_name() -> str:
    raise ModuleNotFoundError("Standard library module 'pwd' was not found")

def _name_of_user(number: int) -> str:
    return ""

def _name_of_group(number: int) -> str:
    return ""

def _gives_files() -> bool:
    return False

def _give(path: str, user: str, group: str, owner: tuple[int, int]) -> None: pass

# What somebody types at the console, without showing it.
def _password(prompt: str, stream: TextIOWrapper | None) -> str | None:
    for letter in prompt:
        putwch(letter)
    found = ""
    while (letter := getwch()) not in ("\r", "\n"):
        if letter == "\x03":
            raise KeyboardInterrupt
        found = found[:-1] if letter == "\b" else found + letter
    putwch("\r")
    putwch("\n")
    return found
