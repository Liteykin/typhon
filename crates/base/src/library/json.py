# Later: JSONEncoder JSONDecoder detect_encoding scanner encoder decoder codecs
# The runtime walks through the value or the text, and the compiler says which types there are.
from io import TextIOBase
from typing import Any

def JsonWrite[T](x: list[T], how: int, indent: str, comma: str, colon: str, classes: str) -> str: ...
def JsonRead[T](text: str, into: list[T], wanted: str) -> int: ...

class JSONDecodeError(ValueError):
    __module__ = "json.decoder"

    def __init__(self, msg: str, doc: str, pos: int) -> None:
        self.msg = msg
        self.doc = doc
        self.pos = pos
        self.lineno = doc.count("\n", 0, pos) + 1
        self.colno = pos - doc.rfind("\n", 0, pos)
        super().__init__(f"{msg}: line {self.lineno} column {self.colno} (char {pos})")

_MESSAGES: tuple[str, ...] = ("Expecting value", "Expecting property name enclosed in double quotes", "Expecting ':' delimiter",
             "Expecting ',' delimiter", "Illegal trailing comma before end of object",
             "Illegal trailing comma before end of array", "Extra data", "Invalid control character at",
             "Unterminated string starting at", "Invalid \\escape", "Invalid \\uXXXX escape",
             "Unexpected UTF-8 BOM (decode using utf-8-sig)")

def dumps[T](obj: T, *, skipkeys: bool = False, ensure_ascii: bool = True, check_circular: bool = True,
             allow_nan: bool = True, indent: int | str | None = None, separators: tuple[str, str] | None = None,
             sort_keys: bool = False) -> str:
    comma, colon = separators or (", " if indent is None else ",", ": ")
    space = indent if isinstance(indent, str) else " " * (indent or 0)
    how = ensure_ascii + 2 * allow_nan + 4 * sort_keys + 8 * (indent is not None)
    return JsonWrite([obj], how, space, comma, colon, "")

def dump[T](obj: T, fp: TextIOBase, *, skipkeys: bool = False, ensure_ascii: bool = True,
            check_circular: bool = True, allow_nan: bool = True, indent: int | str | None = None,
            separators: tuple[str, str] | None = None, sort_keys: bool = False) -> None:
    fp.write(dumps(obj, ensure_ascii=ensure_ascii, allow_nan=allow_nan, indent=indent, separators=separators,
                   sort_keys=sort_keys))

def loads[T = Any](s: str) -> T:
    into: list[T] = []
    wrong = JsonRead(s, into, "")
    if wrong >= 0:
        raise JSONDecodeError(_MESSAGES[wrong % 16], s, wrong // 16)
    return into.pop()

def load[T = Any](fp: TextIOBase) -> T:
    return loads(fp.read())
