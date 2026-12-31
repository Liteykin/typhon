# Unix: curses.ascii
# The characters of ASCII, by their names.
NUL = 0
SOH = 1
STX = 2
ETX = 3
EOT = 4
ENQ = 5
ACK = 6
BEL = 7
BS = 8
HT = 9
TAB = 9
LF = 10
NL = 10
VT = 11
FF = 12
CR = 13
SO = 14
SI = 15
DLE = 16
DC1 = 17
DC2 = 18
DC3 = 19
DC4 = 20
NAK = 21
SYN = 22
ETB = 23
CAN = 24
EM = 25
SUB = 26
ESC = 27
FS = 28
GS = 29
RS = 30
US = 31
SP = 32
DEL = 127
controlnames: list[str] = [
    "NUL", "SOH", "STX", "ETX", "EOT", "ENQ", "ACK", "BEL", "BS", "HT", "LF", "VT", "FF", "CR", "SO", "SI",
    "DLE", "DC1", "DC2", "DC3", "DC4", "NAK", "SYN", "ETB", "CAN", "EM", "SUB", "ESC", "FS", "GS", "RS", "US",
    "SP",
]

def _number(c: int | str) -> int:
    return ord(c) if isinstance(c, str) else c

def isalnum(c: int | str) -> bool:
    return isalpha(c) or isdigit(c)

def isalpha(c: int | str) -> bool:
    return isupper(c) or islower(c)

def isascii(c: int | str) -> bool:
    return 0 <= _number(c) <= 127

def isblank(c: int | str) -> bool:
    return _number(c) in (9, 32)

def iscntrl(c: int | str) -> bool:
    return 0 <= _number(c) <= 31 or _number(c) == 127

def isdigit(c: int | str) -> bool:
    return 48 <= _number(c) <= 57

def isgraph(c: int | str) -> bool:
    return 33 <= _number(c) <= 126

def islower(c: int | str) -> bool:
    return 97 <= _number(c) <= 122

def isprint(c: int | str) -> bool:
    return 32 <= _number(c) <= 126

def ispunct(c: int | str) -> bool:
    return isgraph(c) and not isalnum(c)

def isspace(c: int | str) -> bool:
    return _number(c) in (9, 10, 11, 12, 13, 32)

def isupper(c: int | str) -> bool:
    return 65 <= _number(c) <= 90

def isxdigit(c: int | str) -> bool:
    return isdigit(c) or 65 <= _number(c) <= 70 or 97 <= _number(c) <= 102

def isctrl(c: int | str) -> bool:
    return 0 <= _number(c) < 32

def ismeta(c: int | str) -> bool:
    return _number(c) > 127

def ascii(c: str) -> str:
    return chr(ord(c) & 0x7F)

def ascii(c: int) -> int:
    return c & 0x7F

def ctrl(c: str) -> str:
    return chr(ord(c) & 0x1F)

def ctrl(c: int) -> int:
    return c & 0x1F

def alt(c: str) -> str:
    return chr(ord(c) | 0x80)

def alt(c: int) -> int:
    return c | 0x80

def unctrl(c: int | str) -> str:
    bits = _number(c)
    low = bits & 0x7F
    shown = "^?" if bits == 127 else chr(low) if 32 <= low < 127 else "^" + chr((low | 0x20) + 0x20)
    return "!" + shown if bits & 0x80 else shown
