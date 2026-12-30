# Later: scanner encoder decoder codecs
# The runtime walks through the value or the text, and the compiler says which types there are.
from io import TextIOBase
from typing import Any, Callable, Iterator

def JsonWrite[T](x: list[T], how: int, indent: str, comma: str, colon: str, classes: str) -> str: ...
def JsonRest() -> str: ...
def JsonStarts(how: int, indent: str, comma: str, colon: str, classes: str) -> int: ...
def JsonGoesOn(number: int, values: list[Any]) -> int: ...
def JsonTake(number: int, into: list[str]) -> None: ...
def JsonFails(number: int) -> None: ...
def JsonEnds(number: int) -> None: ...
def JsonRead[T](text: str, into: list[T], wanted: str) -> int: ...
def JsonParts(text: str, start: int, is_strict: int, kinds: list[int], texts: list[str]) -> int: ...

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

def dumps[T](obj: T, *, ensure_ascii: bool = True, check_circular: bool = True, allow_nan: bool = True,
             indent: int | str | None = None, separators: tuple[str, str] | None = None,
             sort_keys: bool = False) -> str:
    comma, colon = separators or (", " if indent is None else ",", ": ")
    space = indent if isinstance(indent, str) else " " * (indent or 0)
    how = ensure_ascii + 2 * allow_nan + 4 * sort_keys + 8 * (indent is not None) + 32 * (not check_circular)
    return JsonWrite([obj], how, space, comma, colon, "")

def dumps(obj: Any, *, skipkeys: bool = False, ensure_ascii: bool = True, check_circular: bool = True,
          allow_nan: bool = True, cls: type[JSONEncoder] | None = None, indent: int | str | None = None,
          separators: tuple[str, str] | None = None, default: Callable[[Any], Any] | None = None,
          sort_keys: bool = False) -> str:
    return (cls or JSONEncoder)(
        skipkeys=skipkeys, ensure_ascii=ensure_ascii, check_circular=check_circular, allow_nan=allow_nan,
        sort_keys=sort_keys, indent=indent, separators=separators, default=default,
    ).encode(obj)

def dump[T](obj: T, fp: TextIOBase, *, ensure_ascii: bool = True, check_circular: bool = True,
            allow_nan: bool = True, indent: int | str | None = None, separators: tuple[str, str] | None = None,
            sort_keys: bool = False) -> None:
    try:
        text = dumps(obj, ensure_ascii=ensure_ascii, check_circular=check_circular, allow_nan=allow_nan,
                     indent=indent, separators=separators, sort_keys=sort_keys)
    except (TypeError, ValueError, RecursionError):
        fp.write(JsonRest())
        raise
    fp.write(text)

def dump(obj: Any, fp: TextIOBase, *, skipkeys: bool = False, ensure_ascii: bool = True, check_circular: bool = True,
         allow_nan: bool = True, cls: type[JSONEncoder] | None = None, indent: int | str | None = None,
         separators: tuple[str, str] | None = None, default: Callable[[Any], Any] | None = None,
         sort_keys: bool = False) -> None:
    encoder = (cls or JSONEncoder)(
        skipkeys=skipkeys, ensure_ascii=ensure_ascii, check_circular=check_circular, allow_nan=allow_nan,
        sort_keys=sort_keys, indent=indent, separators=separators, default=default,
    )
    for piece in encoder.iterencode(obj):
        fp.write(piece)

def _entries(o: Any) -> dict[str, Any]:
    return dict(o)

def _text(o: Any) -> str:
    return o + ""

def _number(o: Any) -> int:
    return int(o)

class JSONEncoder:
    __module__ = "json.encoder"

    item_separator = ", "
    key_separator = ": "

    def __init__(
        self, *, skipkeys: bool = False, ensure_ascii: bool = True, check_circular: bool = True,
        allow_nan: bool = True, sort_keys: bool = False, indent: int | str | None = None,
        separators: tuple[str, str] | None = None, default: Callable[[Any], Any] | None = None,
    ) -> None:
        self.skipkeys = skipkeys
        self.ensure_ascii = ensure_ascii
        self.check_circular = check_circular
        self.allow_nan = allow_nan
        self.sort_keys = sort_keys
        self.indent = indent
        if separators is not None:
            self.item_separator, self.key_separator = separators
        elif indent is not None:
            self.item_separator = ","
        self._default = default

    def default(self, o: Any) -> Any:
        raise TypeError(f"Object of type {type(o).__name__} is not JSON serializable")

    def encode(self, o: Any) -> str:
        if isinstance(o, str):
            return JsonWrite([_text(o)], int(self.ensure_ascii), "", "", "", "")
        return "".join(self.iterencode(o, True))

    # What is written for an object that isn't a list, a dictionary or the like itself.
    def _instead(self, o: Any) -> Any:
        if isinstance(o, dict):
            return _entries(o)
        if isinstance(o, str):
            return _text(o)
        if isinstance(o, int):
            return _number(o)
        return self.default(o) if self._default is None else self._default(o)

    def iterencode(self, o: Any, _one_shot: bool = False) -> Iterator[str]:
        how = (self.ensure_ascii + 2 * self.allow_nan + 4 * self.sort_keys + 8 * (self.indent is not None)
               + 16 * self.skipkeys + 32 * (not self.check_circular) + 64 + 128 * (not _one_shot))
        space = self.indent if isinstance(self.indent, str) else " " * (self.indent or 0)
        number = JsonStarts(how, space, self.item_separator, self.key_separator, "")
        values: list[Any] = [o]
        pieces: list[str] = []
        try:
            # 1 means that the last value waits for another one, and 2 that something went wrong.
            state = JsonGoesOn(number, values)
            while state == 1:
                waiting = values.pop()
                if not _one_shot:
                    JsonTake(number, pieces)
                    yield from pieces
                    pieces.clear()
                values[0] = self._instead(waiting)
                state = JsonGoesOn(number, values)
            JsonTake(number, pieces)
            yield from pieces
            JsonFails(number)
        finally:
            JsonEnds(number)

def loads[T = Any](s: str) -> T:
    into: list[T] = []
    wrong = JsonRead(s, into, "")
    if wrong >= 0:
        raise JSONDecodeError(_MESSAGES[wrong % 16], s, wrong // 16)
    return into.pop()

def loads[B: (bytes, bytearray), T = Any](s: B) -> T:
    return loads(_text_of(bytes(s)))

def loads(s: str | bytes | bytearray, *, cls: Callable[[], JSONDecoder]) -> Any:
    text = _text_with_mark(s)
    return cls().decode(text)

def loads(s: str | bytes | bytearray, *, object_hook: Callable[[dict[str, Any]], Any] | None = None,
          parse_float: Callable[[str], Any] | None = None, parse_int: Callable[[str], Any] | None = None,
          parse_constant: Callable[[str], Any] | None = None,
          object_pairs_hook: Callable[[list[tuple[str, Any]]], Any] | None = None,
          array_hook: Callable[[list[Any]], Any] | None = None) -> Any:
    text = _text_with_mark(s)
    return JSONDecoder(
        object_hook=object_hook, parse_float=parse_float, parse_int=parse_int, parse_constant=parse_constant,
        object_pairs_hook=object_pairs_hook, array_hook=array_hook,
    ).decode(text)

def load[T = Any](fp: TextIOBase) -> T:
    return loads(fp.read())

def load(fp: TextIOBase, *, cls: Callable[[], JSONDecoder]) -> Any:
    return loads(fp.read(), cls=cls)

def load(fp: TextIOBase, *, object_hook: Callable[[dict[str, Any]], Any] | None = None,
         parse_float: Callable[[str], Any] | None = None, parse_int: Callable[[str], Any] | None = None,
         parse_constant: Callable[[str], Any] | None = None,
         object_pairs_hook: Callable[[list[tuple[str, Any]]], Any] | None = None,
         array_hook: Callable[[list[Any]], Any] | None = None) -> Any:
    return loads(fp.read(), object_hook=object_hook, parse_float=parse_float, parse_int=parse_int,
                 parse_constant=parse_constant, object_pairs_hook=object_pairs_hook, array_hook=array_hook)

def _text_with_mark(s: str | bytes | bytearray) -> str:
    text = s if isinstance(s, str) else _text_of(bytes(s))
    if text.startswith("\ufeff"):
        raise JSONDecodeError(_MESSAGES[11], text, 0)
    return text

def _text_of(data: bytes) -> str:
    return data.decode(detect_encoding(data), "surrogatepass")

def detect_encoding(b: bytes) -> str:
    if b.startswith((b"\x00\x00\xfe\xff", b"\xff\xfe\x00\x00")):
        return "utf-32"
    if b.startswith((b"\xfe\xff", b"\xff\xfe")):
        return "utf-16"
    if b.startswith(b"\xef\xbb\xbf"):
        return "utf-8-sig"
    if len(b) >= 4:
        if not b[0]:
            return "utf-16-be" if b[1] else "utf-32-be"
        if not b[1]:
            return "utf-16-le" if b[2] or b[3] else "utf-32-le"
    elif len(b) == 2:
        if not b[0]:
            return "utf-16-be"
        if not b[1]:
            return "utf-16-le"
    return "utf-8"

class JSONDecoder:
    __module__ = "json.decoder"

    def __init__(
        self, *, object_hook: Callable[[dict[str, Any]], Any] | None = None,
        parse_float: Callable[[str], Any] | None = None, parse_int: Callable[[str], Any] | None = None,
        parse_constant: Callable[[str], Any] | None = None, strict: bool = True,
        object_pairs_hook: Callable[[list[tuple[str, Any]]], Any] | None = None,
        array_hook: Callable[[list[Any]], Any] | None = None,
    ) -> None:
        self.object_hook = object_hook
        self._parse_float = parse_float
        self._parse_int = parse_int
        self._parse_constant = parse_constant
        self.strict = strict
        self.object_pairs_hook = object_pairs_hook
        self.array_hook = array_hook

    def decode(self, s: str) -> Any:
        value, end = self.raw_decode(s, len(s) - len(s.lstrip(" \t\n\r")))
        rest = s[end:].lstrip(" \t\n\r")
        if rest:
            raise JSONDecodeError(_MESSAGES[6], s, len(s) - len(rest))
        return value

    def raw_decode(self, s: str, idx: int = 0) -> tuple[Any, int]:
        if idx < 0:
            raise ValueError("idx cannot be negative")
        kinds: list[int] = []
        texts: list[str] = []
        end = JsonParts(s, idx, self.strict, kinds, texts)
        found = self._made(kinds, texts)
        if end % 16 != 15:
            raise JSONDecodeError(_MESSAGES[end % 16], s, end // 16)
        return found[0], end // 16

    # Makes the value from its parts. The numbers are the ones that the runtime gives them.
    def _made(self, kinds: list[int], texts: list[str]) -> list[Any]:
        found: list[Any] = []
        open: list[list[Any]] = []
        keys: list[list[str]] = []
        at = 0
        for kind in kinds:
            if kind == 9:
                keys[-1].append(texts[at])
                at += 1
                continue
            if kind == 10 or kind == 12:
                open.append(found)
                found = []
                if kind == 12:
                    keys.append([])
                continue
            value: Any = None
            if kind == 8:
                value = texts[at]
                at += 1
            elif kind == 7:
                value = float(texts[at]) if self._parse_float is None else self._parse_float(texts[at])
                at += 1
            elif kind == 6:
                value = int(texts[at]) if self._parse_int is None else self._parse_int(texts[at])
                at += 1
            elif kind == 11:
                value = found if self.array_hook is None else self.array_hook(found)
                found = open.pop()
            elif kind == 13:
                value = self._dictionary(keys.pop(), found)
                found = open.pop()
            elif kind > 2:
                name = ("NaN", "Infinity", "-Infinity")[kind - 3]
                value = float(name) if self._parse_constant is None else self._parse_constant(name)
            elif kind > 0:
                value = kind == 1
            found.append(value)
        return found

    def _dictionary(self, keys: list[str], values: list[Any]) -> Any:
        if self.object_pairs_hook is not None:
            return self.object_pairs_hook(list(zip(keys, values)))
        entries: dict[str, Any] = dict(zip(keys, values))
        return entries if self.object_hook is None else self.object_hook(entries)
