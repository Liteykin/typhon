# Unix: grp
# The groups of users of this computer.
from typing import NamedTuple
from builtins.system import SystemUser

class struct_group(NamedTuple):
    gr_name: str
    gr_passwd: str
    gr_gid: int
    gr_mem: list[str]

    def __repr__(self) -> str:
        return f"grp.struct_group(gr_name={self.gr_name!r}, gr_passwd={self.gr_passwd!r}, gr_gid={self.gr_gid}, gr_mem={self.gr_mem!r})"

def _group(text: str) -> struct_group:
    name, password, number, *members = text.split("\0")
    return struct_group(name, password, int(number), members)

def getgrnam(name: str) -> struct_group:
    if "\0" in name:
        raise ValueError("embedded null byte")
    found = SystemUser(3, name, 0)
    if not found:
        raise KeyError(f"getgrnam(): name not found: {name!r}")
    return _group(found)

def getgrgid(id: int) -> struct_group:
    if id < -1:
        raise OverflowError("gid is less than minimum")
    if id >= 1 << 32:
        raise OverflowError("gid is greater than maximum")
    found = SystemUser(4, "", id % (1 << 32))
    if not found:
        raise KeyError(f"getgrgid(): gid not found: {id}")
    return _group(found)

def getgrall() -> list[struct_group]:
    return [_group(line) for line in SystemUser(5, "", 0).split("\n") if line]
