# Unix: pwd
# The users of this computer.
from typing import NamedTuple
from builtins.system import SystemUser

class struct_passwd(NamedTuple):
    pw_name: str
    pw_passwd: str
    pw_uid: int
    pw_gid: int
    pw_gecos: str
    pw_dir: str
    pw_shell: str

    def __repr__(self) -> str:
        return (
            f"pwd.struct_passwd(pw_name={self.pw_name!r}, pw_passwd={self.pw_passwd!r}, pw_uid={self.pw_uid}, pw_gid={self.pw_gid}, "
            f"pw_gecos={self.pw_gecos!r}, pw_dir={self.pw_dir!r}, pw_shell={self.pw_shell!r})"
        )

def _user(text: str) -> struct_passwd:
    name, password, number, group, about, folder, shell = text.split("\0")
    return struct_passwd(name, password, int(number), int(group), about, folder, shell)

def getpwnam(name: str, /) -> struct_passwd:
    if "\0" in name:
        raise ValueError("embedded null byte")
    found = SystemUser(0, name, 0)
    if not found:
        raise KeyError(f"getpwnam(): name not found: {name!r}")
    return _user(found)

def getpwuid(uid: int, /) -> struct_passwd:
    if not -1 <= uid < 1 << 32:
        raise KeyError("getpwuid(): uid not found")
    found = SystemUser(1, "", uid % (1 << 32))
    if not found:
        raise KeyError(f"getpwuid(): uid not found: {uid}")
    return _user(found)

def getpwall() -> list[struct_passwd]:
    return [_user(line) for line in SystemUser(2, "", 0).split("\n") if line]
