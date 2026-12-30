# A text that programs can make their own classes of.
from builtins.values import slice
from sys import maxsize
from typing import Iterable, Iterator, Self

def RefuseLater(allowed: bool, text: str) -> None: ...

class UserString:
    __module__ = "collections"

    def __init__(self, seq: str) -> None:
        self.data: str = seq

    def __init__(self, seq: UserString) -> None:
        self.data = seq.data

    def __init__(self, seq: object) -> None:
        self.data = str(seq)

    def __str__(self) -> str:
        return self.data

    def __repr__(self) -> str:
        return repr(self.data)

    def __int__(self) -> int:
        return int(self.data)

    def __float__(self) -> float:
        return float(self.data)

    def __complex__(self) -> complex:
        return complex(self.data)

    def __hash__(self) -> int:
        return hash(self.data)

    def __eq__(self, string: object) -> bool:
        if isinstance(string, UserString):
            return self.data == string.data
        return isinstance(string, str) and self.data == string

    def __lt__(self, string: UserString) -> bool:
        return self.data < string.data

    def __lt__(self, string: str) -> bool:
        return self.data < string

    def __le__(self, string: UserString) -> bool:
        return self.data <= string.data

    def __le__(self, string: str) -> bool:
        return self.data <= string

    def __gt__(self, string: UserString) -> bool:
        return self.data > string.data

    def __gt__(self, string: str) -> bool:
        return self.data > string

    def __ge__(self, string: UserString) -> bool:
        return self.data >= string.data

    def __ge__(self, string: str) -> bool:
        return self.data >= string

    def __contains__(self, char: UserString) -> bool:
        return char.data in self.data

    def __contains__(self, char: str) -> bool:
        return char in self.data

    def __len__(self) -> int:
        return len(self.data)

    def __getitem__(self, index: int) -> Self:
        return type(self)(self.data[index])

    def __getitem__(self, index: slice) -> Self:
        return type(self)(self.data[index])

    def __iter__(self) -> Iterator[Self]:
        for i in range(len(self)):
            yield self[i]

    def __reversed__(self) -> Iterator[Self]:
        for i in reversed(range(len(self))):
            yield self[i]

    def __add__(self, other: UserString) -> Self:
        return type(self)(self.data + other.data)

    def __add__(self, other: str) -> Self:
        return type(self)(self.data + other)

    def __add__(self, other: object) -> Self:
        return type(self)(self.data + str(other))

    def __radd__(self, other: str) -> Self:
        return type(self)(other + self.data)

    def __radd__(self, other: object) -> Self:
        return type(self)(str(other) + self.data)

    def __mul__(self, n: int) -> Self:
        return type(self)(self.data * n)

    def __rmul__(self, n: int) -> Self:
        return type(self)(self.data * n)

    def __mod__(self, args: object) -> Self:
        RefuseLater(False, "`%` for a `UserString` is not supported yet")
        return self

    def __rmod__(self, template: object) -> Self:
        RefuseLater(False, "`%` for a `UserString` is not supported yet")
        return self

    def capitalize(self) -> Self:
        return type(self)(self.data.capitalize())

    def casefold(self) -> Self:
        return type(self)(self.data.casefold())

    def center(self, width: int, fillchar: str = " ", /) -> Self:
        return type(self)(self.data.center(width, fillchar))

    def count(self, sub: UserString, start: int = 0, end: int = maxsize) -> int:
        return self.data.count(sub.data, start, end)

    def count(self, sub: str, start: int = 0, end: int = maxsize) -> int:
        return self.data.count(sub, start, end)

    def removeprefix(self, prefix: UserString, /) -> Self:
        return type(self)(self.data.removeprefix(prefix.data))

    def removeprefix(self, prefix: str, /) -> Self:
        return type(self)(self.data.removeprefix(prefix))

    def removesuffix(self, suffix: UserString, /) -> Self:
        return type(self)(self.data.removesuffix(suffix.data))

    def removesuffix(self, suffix: str, /) -> Self:
        return type(self)(self.data.removesuffix(suffix))

    def encode(self, encoding: str | None = "utf-8", errors: str | None = "strict") -> bytes:
        return self.data.encode("utf-8" if encoding is None else encoding, "strict" if errors is None else errors)

    def endswith(self, suffix: str, start: int = 0, end: int = maxsize) -> bool:
        return self.data.endswith(suffix, start, end)

    def endswith(self, suffix: tuple[str, ...], start: int = 0, end: int = maxsize) -> bool:
        return any([self.data.endswith(one, start, end) for one in suffix])

    def expandtabs(self, tabsize: int = 8) -> Self:
        return type(self)(self.data.expandtabs(tabsize))

    def find(self, sub: UserString, start: int = 0, end: int = maxsize) -> int:
        return self.data.find(sub.data, start, end)

    def find(self, sub: str, start: int = 0, end: int = maxsize) -> int:
        return self.data.find(sub, start, end)

    def format(self, /, *args: object, **kwds: object) -> str:
        RefuseLater(False, "`format` of a `UserString` is not supported yet")
        return self.data

    def format_map(self, mapping: object) -> str:
        RefuseLater(False, "`format_map` of a `UserString` is not supported yet")
        return self.data

    def index(self, sub: UserString, start: int = 0, end: int = maxsize) -> int:
        return self.data.index(sub.data, start, end)

    def index(self, sub: str, start: int = 0, end: int = maxsize) -> int:
        return self.data.index(sub, start, end)

    def isalpha(self) -> bool:
        return self.data.isalpha()

    def isalnum(self) -> bool:
        return self.data.isalnum()

    def isascii(self) -> bool:
        return self.data.isascii()

    def isdecimal(self) -> bool:
        return self.data.isdecimal()

    def isdigit(self) -> bool:
        return self.data.isdigit()

    def isidentifier(self) -> bool:
        return self.data.isidentifier()

    def islower(self) -> bool:
        return self.data.islower()

    def isnumeric(self) -> bool:
        return self.data.isnumeric()

    def isprintable(self) -> bool:
        return self.data.isprintable()

    def isspace(self) -> bool:
        return self.data.isspace()

    def istitle(self) -> bool:
        return self.data.istitle()

    def isupper(self) -> bool:
        return self.data.isupper()

    def join(self, seq: Iterable[str]) -> str:
        return self.data.join(seq)

    def ljust(self, width: int, fillchar: str = " ", /) -> Self:
        return type(self)(self.data.ljust(width, fillchar))

    def lower(self) -> Self:
        return type(self)(self.data.lower())

    def lstrip(self, chars: str | None = None) -> Self:
        return type(self)(self.data.lstrip(chars))

    def partition(self, sep: str) -> tuple[str, str, str]:
        return self.data.partition(sep)

    def replace(self, old: str | UserString, new: str | UserString, maxsplit: int = -1) -> Self:
        before = old.data if isinstance(old, UserString) else old
        after = new.data if isinstance(new, UserString) else new
        return type(self)(self.data.replace(before, after, maxsplit))

    def rfind(self, sub: UserString, start: int = 0, end: int = maxsize) -> int:
        return self.data.rfind(sub.data, start, end)

    def rfind(self, sub: str, start: int = 0, end: int = maxsize) -> int:
        return self.data.rfind(sub, start, end)

    def rindex(self, sub: UserString, start: int = 0, end: int = maxsize) -> int:
        return self.data.rindex(sub.data, start, end)

    def rindex(self, sub: str, start: int = 0, end: int = maxsize) -> int:
        return self.data.rindex(sub, start, end)

    def rjust(self, width: int, fillchar: str = " ", /) -> Self:
        return type(self)(self.data.rjust(width, fillchar))

    def rpartition(self, sep: str) -> tuple[str, str, str]:
        return self.data.rpartition(sep)

    def rstrip(self, chars: str | None = None) -> Self:
        return type(self)(self.data.rstrip(chars))

    def split(self, sep: str | None = None, maxsplit: int = -1) -> list[str]:
        return self.data.split(sep, maxsplit)

    def rsplit(self, sep: str | None = None, maxsplit: int = -1) -> list[str]:
        return self.data.rsplit(sep, maxsplit)

    def splitlines(self, keepends: bool = False) -> list[str]:
        return self.data.splitlines(keepends)

    def startswith(self, prefix: str, start: int = 0, end: int = maxsize) -> bool:
        return self.data.startswith(prefix, start, end)

    def startswith(self, prefix: tuple[str, ...], start: int = 0, end: int = maxsize) -> bool:
        return any([self.data.startswith(one, start, end) for one in prefix])

    def strip(self, chars: str | None = None) -> Self:
        return type(self)(self.data.strip(chars))

    def swapcase(self) -> Self:
        return type(self)(self.data.swapcase())

    def title(self) -> Self:
        return type(self)(self.data.title())

    def translate(self, table: dict[int, str]) -> Self:
        return type(self)(self.data.translate(table))

    def translate(self, table: dict[int, int]) -> Self:
        return type(self)(self.data.translate(table))

    def translate(self, table: dict[int, int | None]) -> Self:
        return type(self)(self.data.translate(table))

    def upper(self) -> Self:
        return type(self)(self.data.upper())

    def zfill(self, width: int) -> Self:
        return type(self)(self.data.zfill(width))
