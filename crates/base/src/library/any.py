# What Python does with values that are only known to be something, where the program says `Any`.
# The compiler calls `_any__add__` for `+`, and so on. What nobody asks for isn't there.
from collections.abc import Callable, Iterable
from typing import Any, Never, Protocol, cast, runtime_checkable

def _same(x: Any) -> Any:
    return x

def _name(x: Any) -> str:
    return type(x).__name__

# What most messages call the type of a value. They add the module to those that Python has in C.
def _shown(x: Any) -> str:
    in_c = (
        " _asyncio.Future _asyncio.Task _bz2.BZ2Compressor _bz2.BZ2Decompressor _contextvars.Context"
        " _contextvars.ContextVar _contextvars.Token _hashlib.HASH _io.BufferedRWPair _io.BufferedRandom"
        " _io.BufferedReader _io.BufferedWriter _io.BytesIO _io.FileIO _io.IncrementalNewlineDecoder _io.StringIO"
        " _io.TextIOWrapper _lzma.LZMADecompressor _queue.SimpleQueue _struct.Struct array.array"
        " collections.OrderedDict collections.defaultdict collections.deque datetime.IsoCalendarDate datetime.date"
        " datetime.datetime datetime.time datetime.timedelta datetime.timezone datetime.tzinfo decimal.Context"
        " decimal.Decimal functools._PlaceholderType functools.partial grp.struct_group itertools.count"
        " itertools.cycle itertools.repeat os.stat_result os.statvfs_result os.terminal_size posix.DirEntry"
        " posix.times_result posix.uname_result posix.waitid_result pwd.struct_passwd pyexpat.xmlparser re.Match"
        " re.Pattern resource.struct_rusage select.poll string.templatelib.Interpolation"
        " string.templatelib.Template time.struct_time types.SimpleNamespace unicodedata.Segment unicodedata.UCD"
        " weakref.CallableProxyType weakref.ProxyType weakref.ReferenceType zlib.Compress zlib.Decompress"
        " zoneinfo.ZoneInfo "
    )
    whole = f"{type(x).__module__}.{_name(x)}"
    return whole if f" {whole} " in in_c else _name(x)

# What the others call it, which add the module to all types but those of `builtins` and `__main__`.
def _shown_whole(x: Any) -> str:
    module, name = type(x).__module__, type(x).__qualname__
    return name if module in ("builtins", "__main__") else f"{module}.{name}"

def RefuseLater(allowed: bool, text: str) -> None: ...

# Python could have an answer for these, and nothing here has.
def _refuse_later(x: Any) -> None:
    kind = _name(x)
    RefuseLater(kind not in ("set", "frozenset"), "this operation with a set that is an `Any` is not supported yet")
    RefuseLater(kind not in ("bytes", "bytearray"), "this operation with bytes that are an `Any` is not supported yet")
    RefuseLater(kind != "EnumType", "this operation with an enum that is an `Any` is not supported yet")

def _no_operator(op: str, a: Any, b: Any) -> Never:
    _refuse_later(a)
    _refuse_later(b)
    raise TypeError(f"unsupported operand type(s) for {op}: '{_shown(a)}' and '{_shown(b)}'")

def _any__add__(a: Any, b: Any) -> Any:
    if (own := a.__add__(b)) is not None or (own := b.__radd__(a)) is not None:
        return own
    return _sum(a, b, "+")

def _sum(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, (int, float)):
        if isinstance(b, (int, float)):
            return a + b
    elif isinstance(a, str):
        if isinstance(b, str):
            return a + b
        raise TypeError(f'can only concatenate str (not "{_shown(b)}") to str')
    elif isinstance(a, list):
        if isinstance(b, list):
            both: list[Any] = [*a, *b]
            return both
        raise TypeError(f'can only concatenate list (not "{_shown(b)}") to list')
    elif isinstance(a, tuple):
        if isinstance(b, tuple):
            parts: list[Any] = [*a, *b]
            return tuple(parts)
        raise TypeError(f'can only concatenate tuple (not "{_shown(b)}") to tuple')
    _no_operator(op, a, b)

def _any__iadd__(a: Any, b: Any) -> Any:
    if (own := a.__iadd__(b)) is not None:
        return own
    if (own := a.__add__(b)) is not None or (own := b.__radd__(a)) is not None:
        return own
    if isinstance(a, list):
        _any_method_extend(a, b)
        return a
    return _sum(a, b, "+=")

def _any__sub__(a: Any, b: Any) -> Any:
    if (own := a.__sub__(b)) is not None or (own := b.__rsub__(a)) is not None:
        return own
    return _difference(a, b, "-")

def _any__isub__(a: Any, b: Any) -> Any:
    if (own := a.__isub__(b)) is not None:
        return own
    if (own := a.__sub__(b)) is not None or (own := b.__rsub__(a)) is not None:
        return own
    return _difference(a, b, "-=")

def _difference(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a - b
    _no_operator(op, a, b)

def _any__mul__(a: Any, b: Any) -> Any:
    if (own := a.__mul__(b)) is not None or (own := b.__rmul__(a)) is not None:
        return own
    return _product(a, b, "*")

def _product(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a * b
    if isinstance(a, (str, list, tuple)):
        if isinstance(b, int):
            return _repeated(a, int(b))
        raise TypeError(f"can't multiply sequence by non-int of type '{_shown(b)}'")
    if isinstance(b, (str, list, tuple)):
        if isinstance(a, int):
            return _repeated(b, int(a))
        raise TypeError(f"can't multiply sequence by non-int of type '{_shown(a)}'")
    _no_operator(op, a, b)

def _repeated(whole: Any, count: int) -> Any:
    if isinstance(whole, str):
        return whole * count
    items: list[Any] = list(whole)
    items = items * count
    return items if isinstance(whole, list) else tuple(items)

def _any__imul__(a: Any, b: Any) -> Any:
    if (own := a.__imul__(b)) is not None:
        return own
    if (own := a.__mul__(b)) is not None or (own := b.__rmul__(a)) is not None:
        return own
    if isinstance(a, list) and isinstance(b, int):
        items = cast(list[Any], a)
        items *= int(b)
        return items
    return _product(a, b, "*=")

def _any__truediv__(a: Any, b: Any) -> Any:
    if (own := a.__truediv__(b)) is not None or (own := b.__rtruediv__(a)) is not None:
        return own
    return _quotient(a, b, "/")

def _any__itruediv__(a: Any, b: Any) -> Any:
    if (own := a.__itruediv__(b)) is not None:
        return own
    if (own := a.__truediv__(b)) is not None or (own := b.__rtruediv__(a)) is not None:
        return own
    return _quotient(a, b, "/=")

def _quotient(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a / b
    _no_operator(op, a, b)

def _any__floordiv__(a: Any, b: Any) -> Any:
    if (own := a.__floordiv__(b)) is not None or (own := b.__rfloordiv__(a)) is not None:
        return own
    return _whole_quotient(a, b, "//")

def _any__ifloordiv__(a: Any, b: Any) -> Any:
    if (own := a.__ifloordiv__(b)) is not None:
        return own
    if (own := a.__floordiv__(b)) is not None or (own := b.__rfloordiv__(a)) is not None:
        return own
    return _whole_quotient(a, b, "//=")

def _whole_quotient(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a // b
    _no_operator(op, a, b)

def _any__mod__(a: Any, b: Any) -> Any:
    if (own := a.__mod__(b)) is not None:
        return own
    return _remainder(a, b, "%")

def _any__imod__(a: Any, b: Any) -> Any:
    if (own := a.__imod__(b)) is not None:
        return own
    if (own := a.__mod__(b)) is not None:
        return own
    return _remainder(a, b, "%=")

def _remainder(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, str):
        return _filled_or_asked(a, b)
    if (own := b.__rmod__(a)) is not None:
        return own
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a % b
    _no_operator(op, a, b)

# A text fills in every value. It asks only those first whose class is based on `str`.
def _filled_or_asked(template: Any, values: Any) -> Any:
    is_text = isinstance(values, str)
    if is_text and (own := values.__rmod__(template)) is not None:
        return own
    return _filled(cast(str, template), values)

def _any_format(template: str, values: Any) -> str:
    return cast(str, _filled_or_asked(template, values))

# `template % (value, value)`
def _any_format_all(template: str, *values: Any) -> str:
    return _filled(template, values)

# The same for bytes, whose texts have one letter for each byte.
def _any_format_bytes(template: bytes, values: Any) -> bytes:
    return _filled(template.decode("latin-1"), values, _in_bytes).encode("latin-1")

def _any_format_bytearray(template: bytearray, values: Any) -> bytearray:
    return bytearray(_filled(template.decode("latin-1"), values, _in_bytes).encode("latin-1"))

# `template % values`. Only bytes have something that says what a value is `in_bytes`.
def _filled(template: str, values: Any, in_bytes: Callable[[str, Any, str], str] | None = None) -> str:
    is_bytes = in_bytes is not None
    given: list[Any] = [*values] if isinstance(values, tuple) else [values]
    done: list[str] = []
    size, used, at, by_key = len(template), 0, 0, False
    while True:
        start = template.find("%", at)
        if start < 0:
            done.append(template[at:])
            break
        done.append(template[at:start])
        at = start + 1
        if template[at:at + 1] == "%":
            done.append("%")
            at += 1
            continue
        about = f"format argument {used + 1}" if isinstance(values, tuple) else "format argument"
        value: Any = None
        has_key = template[at:at + 1] == "("
        if has_key:
            if not isinstance(values, (dict, list)):
                raise TypeError(f"format requires a mapping, not {_shown_whole(values)}")
            at, depth = at + 1, 1
            while depth > 0:
                if at == size:
                    raise ValueError(f"stray % or incomplete format key at position {start}")
                depth += 1 if template[at] == "(" else -1 if template[at] == ")" else 0
                at += 1
            key = template[start + 2:at - 1]
            by_key = True
            if is_bytes:
                named = key.encode("latin-1")
                value, about = _any__getitem__(values, named), f"format argument {named!r}"
            else:
                value, about = _any__getitem__(values, key), f"format argument {key!r}"
        elif by_key:
            raise ValueError(f"format requires a parenthesised mapping key at position {start}")
        flags = ""
        while at < size and template[at] in "-+ #0":
            flags += template[at]
            at += 1
        width, precision = 0, -1
        for what in ("width", "precision"):
            is_width, amount = what == "width", 0
            if not is_width and template[at:at + 1] != ".":
                break
            at += 0 if is_width else 1
            if template[at:at + 1] == "*":
                if has_key:
                    raise ValueError(f"* cannot be used with a parenthesised mapping key at position {start}")
                if used == len(given) or not isinstance(values, tuple):
                    raise TypeError(f"not enough arguments for format string (got {len(given)})")
                wanted = given[used]
                used, at = used + 1, at + 1
                if not isinstance(wanted, int):
                    raise TypeError(f"{about}: * requires int, not {_shown_whole(wanted)}")
                amount = int(wanted)
                if not is_width and amount > 2147483647:
                    raise OverflowError(f"{about}: too big for precision")
                about = f"format argument {used + 1}"
            while at < size and "0" <= template[at] <= "9":
                digit = int(template[at])
                if amount > ((9223372036854775807 if is_width else 2147483647) - digit) // 10:
                    raise ValueError(f"{what} too big at position {start}")
                amount = amount * 10 + digit
                at += 1
            width, precision = (amount, -1) if is_width else (width, max(amount, 0))
        if width < 0:
            flags, width = flags + "-", -width
        if template[at:at + 1] in ("h", "l", "L"):
            at += 1
        if at == size:
            raise ValueError(f"stray % at position {start}")
        kind = template[at]
        at += 1
        if not has_key:
            if used == len(given):
                raise TypeError(f"not enough arguments for format string (got {used})")
            value = given[used]
            used += 1
        if kind not in "sracdiuoxXeEfFgG" and not (is_bytes and kind == "b"):
            if "a" <= kind <= "z" or "A" <= kind <= "Z":
                raise ValueError(f"unsupported format %{kind} at position {start}")
            code = f"U+{ord(kind):04X}"
            if is_bytes and not " " <= kind <= "~":
                raise ValueError(
                    f"stray % at position {start} or unexpected format character with code {ord(kind):#04x} at position {at - 1}"
                )
            shown = f"'{kind}'" if " " <= kind <= "~" and kind != "'" else '"\'"' if kind == "'" else f"'{kind}' ({code})" if kind.isprintable() else code
            raise ValueError(
                f"stray % at position {start} or unexpected format character {shown} at position {at - 1}"
            )
        if in_bytes is not None and kind in "bsrc":
            value, kind = in_bytes(kind, value, about), "s"
        done.append(_filled_in(value, kind, flags, width, precision, about))
    if used < len(given) and not isinstance(values, (dict, list)):
        raise TypeError(
            f"not all arguments converted during {'bytes' if is_bytes else 'string'} formatting (required {used}, got {len(given)})"
        )
    return "".join(done)

# A text with one letter for each byte.
def _letters_of(x: Any) -> str | None:
    if isinstance(x, bytes):
        return x.decode("latin-1")
    if isinstance(x, bytearray):
        return x.decode("latin-1")
    return None

@runtime_checkable
class _HasBytes(Protocol):
    def __bytes__(self) -> bytes: ...

def _in_bytes(kind: str, x: Any, about: str) -> str:
    if kind == "r":
        return ascii(x)
    if kind == "c":
        return _byte_of(x, about)
    if (letters := _letters_of(x)) is not None:
        return letters
    if isinstance(x, _HasBytes) and (letters := _letters_of(x.__bytes__())) is not None:
        return letters
    wants = "%b requires a bytes-like object, or an object that implements __bytes__"
    raise TypeError(f"{about}: {wants}, not {_shown_whole(x)}")

def _byte_of(x: Any, about: str) -> str:
    if isinstance(x, int):
        if not 0 <= x < 256:
            raise OverflowError(f"{about}: %c argument not in range(256)")
        return chr(int(x))
    wants = f"{about}: %c requires an integer in range(256) or a single byte, not"
    if (letters := _letters_of(x)) is None:
        raise TypeError(f"{wants} {_shown_whole(x)}")
    if len(letters) != 1:
        raise TypeError(f"{wants} a {_name(x)} object of length {len(letters)}")
    return letters

def _filled_in(x: Any, kind: str, flags: str, width: int, precision: int, about: str) -> str:
    sign, text, is_number = "", "", False
    if kind in "sra":
        text = str(x) if kind == "s" else repr(x) if kind == "r" else ascii(x)
        if precision >= 0:
            text = text[:precision]
    elif kind == "c":
        wants = f"{about}: %c requires an integer or a unicode character, not"
        if isinstance(x, int):
            if not 0 <= x < 0x110000:
                raise OverflowError(f"{about}: %c argument not in range(0x110000)")
            text = chr(int(x))
        elif not isinstance(x, str):
            raise TypeError(f"{wants} {_shown_whole(x)}")
        elif len(x) != 1:
            raise TypeError(f"{wants} a string of length {len(x)}")
        else:
            text = x
    elif kind in "diuoxX":
        if not isinstance(x, (int, float)) or isinstance(x, float) and kind not in "diu":
            _refuse_number(x)
            wants = "a real number" if kind in "diu" else "an integer"
            raise TypeError(f"{about}: %{kind} requires {wants}, not {_shown_whole(x)}")
        whole = int(x)
        text = f"{whole:o}" if kind == "o" else f"{whole:x}" if kind == "x" else f"{whole:X}" if kind == "X" else f"{whole}"
        sign, text = ("-", text[1:]) if whole < 0 else ("", text)
        text = text.zfill(precision)
        is_number = True
    else:
        if not isinstance(x, (int, float)):
            _refuse_number(x)
            raise TypeError(f"{about}: %{kind} requires a real number, not {_shown_whole(x)}")
        text = _written(float(x), kind, 6 if precision < 0 else precision, "#" in flags)
        sign, text = ("-", text[1:]) if text[0] == "-" else ("", text)
        is_number = True
    if is_number and sign == "":
        sign = "+" if "+" in flags else " " if " " in flags else ""
    if "#" in flags and kind in "oxX":
        sign += "0" + kind
    if "-" in flags:
        return (sign + text).ljust(width)
    if is_number and "0" in flags:
        return sign + text.rjust(width - len(sign), "0")
    return (sign + text).rjust(width)

def _written(x: float, kind: str, digits: int, has_all: bool) -> str:
    if kind in "eE":
        text = f"{x:#.{digits}e}" if has_all else f"{x:.{digits}e}"
    elif kind in "fF":
        text = f"{x:#.{digits}f}" if has_all else f"{x:.{digits}f}"
    else:
        text = f"{x:#.{digits}g}" if has_all else f"{x:.{digits}g}"
    return text.upper() if kind in "EFG" else text

# `template.format(...)`
def _any_fill(template: str, /, *values: Any, **named: Any) -> str:
    return _Fields([*values], named).fill(template, 2)

# `template.format_map(mapping)`
def _any_fill_from(template: str, mapping: Any, /) -> str:
    return _Fields(None, mapping).fill(template, 2)

class _Fields:
    def __init__(self, values: list[Any] | None, named: Any) -> None:
        self.values, self.named = values, named
        # How many places had no number, and whether one had.
        self.used = 0
        self.has_numbers = False

    def fill(self, template: str, depth: int) -> str:
        done: list[str] = []
        at, size = 0, len(template)
        while at < size:
            start = at
            while at < size and template[at] not in "{}":
                at += 1
            done.append(template[start:at])
            if at == size:
                break
            brace = template[at]
            at += 1
            if template[at:at + 1] == brace:
                done.append(brace)
                at += 1
            elif at == size or brace == "}":
                raise ValueError(f"Single '{brace}' encountered in format string")
            else:
                at = self.field(template, at, depth, done)
        return "".join(done)

    def field(self, template: str, at: int, depth: int, done: list[str]) -> int:
        start, size = at, len(template)
        while at < size and template[at] not in "}:!":
            if template[at] == "{":
                raise ValueError("unexpected '{' in field name")
            if template[at] == "[":
                while at < size and template[at] != "]":
                    at += 1
            else:
                at += 1
        if at == size:
            raise ValueError("expected '}' before end of string")
        value = self.find(template[start:at])
        kind = ""
        if template[at] == "!":
            if at + 1 == size:
                raise ValueError("end of string while looking for conversion specifier")
            kind = template[at + 1]
            at += 2
            if at == size:
                raise ValueError("unmatched '{' in format spec")
            if template[at] not in ":}":
                raise ValueError("expected ':' after conversion specifier")
        how = ""
        if template[at] == ":":
            start, open = at + 1, 1
            while open > 0:
                at += 1
                if at == size:
                    raise ValueError("unmatched '{' in format spec")
                open += 1 if template[at] == "{" else -1 if template[at] == "}" else 0
            how = template[start:at]
        if kind not in "rsa":
            shown = kind if " " < kind < "\x7f" else f"\\x{ord(kind):x}"
            raise ValueError(f"Unknown conversion specifier {shown}")
        if "{" in how:
            if depth == 1:
                raise ValueError("Max string recursion exceeded")
            how = self.fill(how, depth - 1)
        if kind == "":
            done.append(_formatted(value, how))
        else:
            text = repr(value) if kind == "r" else str(value) if kind == "s" else ascii(value)
            done.append(_formatted(text, how))
        return at + 1

    def find(self, name: str) -> Any:
        at = 0
        while at < len(name) and name[at] not in ".[":
            at += 1
        value, size = self.first(name[:at]), len(name)
        while at < size:
            if name[at] == ".":
                start = at + 1
                at = start
                while at < size and name[at] not in ".[":
                    at += 1
                part = name[start:at]
                if part == "":
                    raise ValueError("Empty attribute in format string")
                RefuseLater(False, "an attribute in a format that isn't written out is not supported yet")
            elif name[at] == "[":
                start, at = at + 1, name.find("]", at)
                if at < 0:
                    raise ValueError("Missing ']' in format string")
                part = name[start:at]
                at += 1
                if part == "":
                    raise ValueError("Empty attribute in format string")
                number = _place(part)
                value = _any__getitem__(value, part if number is None else number)
            else:
                raise ValueError("Only '.' or '[' may follow ']' in format field specifier")
        return value

    def first(self, name: str) -> Any:
        number = _place(name)
        if name != "" and number is None:
            return _any__getitem__(self.named, name)
        if number is None:
            if self.has_numbers:
                raise ValueError("cannot switch from manual field specification to automatic field numbering")
            number = self.used
            self.used += 1
        elif self.used > 0:
            raise ValueError("cannot switch from automatic field numbering to manual field specification")
        else:
            self.has_numbers = True
        if self.values is None:
            raise ValueError("Format string contains positional fields")
        if number >= len(self.values):
            raise IndexError(f"Replacement index {number} out of range for positional args tuple")
        return self.values[number]

def _place(text: str) -> int | None:
    if not text.isdecimal():
        return None
    number = int(text)
    if number > 9223372036854775807:
        raise ValueError("Too many decimal digits in format string")
    return number

# `f"{x:{how}}"`
def _formatted(x: Any, how: str) -> str:
    if (own := x.__format__(how)) is not None:
        return cast(str, own)
    if how == "":
        return str(x)
    if isinstance(x, str):
        return _Spec(x, how, "<").text(str(x))
    if isinstance(x, int):
        return _Spec(x, how, ">").whole(int(x))
    if isinstance(x, float):
        return _Spec(x, how, ">").real(float(x))
    raise TypeError(f"unsupported format string passed to {_shown(x)}.__format__")

def _formatted_str(x: Any, how: str) -> str:
    return _formatted(str(x), how)

def _formatted_repr(x: Any, how: str) -> str:
    return _formatted(repr(x), how)

def _formatted_ascii(x: Any, how: str) -> str:
    return _formatted(ascii(x), how)

# What stands after the colon in `f"{x:*>+10,.2f}"`.
class _Spec:
    def __init__(self, x: Any, how: str, align: str) -> None:
        self.name = _name(x)
        self.fill, self.align = " ", align
        at, has_align, has_fill = 0, False, False
        if how[1:2] in ("<", ">", "=", "^"):
            self.fill, self.align, at, has_align, has_fill = how[0], how[1], 2, True, True
        elif how[0] in "<>=^":
            self.align, at, has_align = how[0], 1, True
        self.sign = ""
        if how[at:at + 1] in ("+", "-", " "):
            self.sign = how[at]
            at += 1
        self.no_minus = how[at:at + 1] == "z"
        at += self.no_minus
        self.alternate = how[at:at + 1] == "#"
        at += self.alternate
        if how[at:at + 1] == "0" and not has_fill:
            self.fill = "0"
            if not has_align and align == ">":
                self.align = "="
            at += 1
        self.width, at = self.number(how, at)
        self.group, at = self.separator(how, at)
        self.precision, self.group_after = -1, ""
        if how[at:at + 1] == ".":
            self.precision, end = self.number(how, at + 1)
            self.group_after, at = self.separator(how, end)
            if self.precision < 0 and self.group_after == "":
                raise ValueError("Format specifier missing precision")
        if len(how) - at > 1:
            raise ValueError(f"Invalid format specifier '{how}' for object of type '{self.name}'")
        self.kind = how[at:]
        kind = "s" if self.kind == "" and align == "<" else self.kind
        if self.group != "" and kind not in ("", *"defgEG%F") and (self.group == "," or kind not in "boxX"):
            raise ValueError(f"Cannot specify '{self.group}' with {_letter(kind)}.")
        if self.group_after != "" and kind == "n":
            raise ValueError(f"Cannot specify '{self.group_after}' with 'n'.")

    def number(self, how: str, at: int) -> tuple[int, int]:
        start = at
        while how[at:at + 1].isdecimal():
            at += 1
        if at == start:
            return -1, at
        number = int(how[start:at])
        if number > 9223372036854775807:
            raise ValueError("Too many decimal digits in format string")
        return number, at

    def separator(self, how: str, at: int) -> tuple[str, int]:
        group = how[at:at + 1]
        if group != "," and group != "_":
            return "", at
        if how[at + 1:at + 2] == ("_" if group == "," else ","):
            raise ValueError("Cannot specify both ',' and '_'.")
        return group, at + 1

    def unknown(self) -> Never:
        raise ValueError(f"Unknown format code {_letter(self.kind)} for object of type '{self.name}'")

    def text(self, text: str) -> str:
        if self.kind not in ("", "s"):
            self.unknown()
        if self.sign != "":
            wrong = "Space" if self.sign == " " else "Sign"
            raise ValueError(f"{wrong} not allowed in string format specifier")
        if self.no_minus:
            raise ValueError("Negative zero coercion (z) not allowed in string format specifier")
        if self.alternate:
            raise ValueError("Alternate form (#) not allowed in string format specifier")
        if self.align == "=":
            raise ValueError("'=' alignment not allowed in string format specifier")
        return self.pad(text if self.precision < 0 else text[:self.precision])

    def pad(self, text: str) -> str:
        width = max(self.width, 0)
        if self.align == "<":
            return text.ljust(width, self.fill)
        if self.align == "^":
            before = max(width - len(text), 0) // 2
            return (self.fill * before + text).ljust(width, self.fill)
        return text.rjust(width, self.fill)

    def whole(self, x: int) -> str:
        kind = self.kind
        if kind not in ("", "d", "n", "b", "o", "x", "X", "c"):
            if kind not in ("e", "f", "g", "E", "F", "G", "%"):
                self.unknown()
            return self.real(float(x))
        if self.precision >= 0:
            raise ValueError("Precision not allowed in integer format specifier")
        if self.no_minus:
            raise ValueError("Negative zero coercion (z) not allowed in integer format specifier")
        if kind == "c":
            if self.sign != "":
                raise ValueError("Sign not allowed with integer format specifier 'c'")
            if self.alternate:
                raise ValueError("Alternate form (#) not allowed with integer format specifier 'c'")
            if not -9223372036854775808 <= x <= 9223372036854775807:
                raise OverflowError("Python int too large to convert to C long")
            if not 0 <= x < 0x110000:
                raise OverflowError("%c arg not in range(0x110000)")
            return self.together("", chr(x), "")
        size = abs(x)
        text = f"{size:b}" if kind == "b" else f"{size:o}" if kind == "o" else f"{size:x}" if kind in ("x", "X") else f"{size}"
        prefix = "0" + kind if self.alternate and kind in ("b", "o", "x", "X") else ""
        minus = self.sign_of(x < 0)
        if kind == "X":
            text = text.upper()
        return self.together(minus + prefix, text, "")

    def real(self, x: float) -> str:
        kind, precision = self.kind, self.precision
        if kind not in ("", "e", "E", "f", "F", "g", "G", "%", "n"):
            self.unknown()
        if precision > 2147483647:
            raise ValueError("precision too big")
        digits = 6 if precision < 0 else precision
        size = abs(x)
        if kind == "%":
            size *= 100
        if kind in ("f", "F", "%"):
            text = f"{size:#.{digits}f}" if self.alternate else f"{size:.{digits}f}"
        elif kind in ("e", "E"):
            text = f"{size:#.{digits}e}" if self.alternate else f"{size:.{digits}e}"
        elif kind != "":
            text = f"{size:#.{digits}g}" if self.alternate else f"{size:.{digits}g}"
        elif precision >= 0:
            text = f"{size:#.{digits}}" if self.alternate else f"{size:.{digits}}"
        else:
            text = f"{size:#}" if self.alternate else repr(size)
        if kind in ("E", "F", "G"):
            text = text.upper()
        is_negative = x < 0 or x == 0 and repr(x) == "-0.0"
        if self.no_minus and is_negative and not any("1" <= digit <= "9" for digit in text.split("e")[0].split("E")[0]):
            is_negative = "inf" in text.lower()
        end = 0
        while end < len(text) and "0" <= text[end] <= "9":
            end += 1
        rest = text[end:] + ("%" if kind == "%" else "")
        if self.group_after != "" and rest[:1] == ".":
            end_after = 1
            while end_after < len(rest) and "0" <= rest[end_after] <= "9":
                end_after += 1
            after = rest[1:end_after]
            parts = [after[at:at + 3] for at in range(0, len(after), 3)]
            rest = "." + self.group_after.join(parts) + rest[end_after:]
        return self.together(self.sign_of(is_negative), text[:end], rest)

    def sign_of(self, is_negative: bool) -> str:
        return "-" if is_negative else self.sign if self.sign != "-" else ""

    # The sign, the digits before the point, and all that comes after them.
    def together(self, sign: str, digits: str, rest: str) -> str:
        room = self.width - len(sign) - len(rest)
        if self.group != "" and digits != "":
            count = 4 if self.kind in ("b", "o", "x", "X") else 3
            grouped = self.grouped(digits, count)
            if self.fill == "0" and self.align == "=":
                while len(grouped) < room:
                    digits = "0" + digits
                    grouped = self.grouped(digits, count)
            digits = grouped
        if self.align == "=":
            return sign + digits.rjust(room, self.fill) + rest
        return self.pad(sign + digits + rest)

    def grouped(self, digits: str, count: int) -> str:
        first = len(digits) % count
        parts = [digits[:first]] if first > 0 else []
        parts += [digits[at:at + count] for at in range(first, len(digits), count)]
        return self.group.join(parts)

def _letter(kind: str) -> str:
    return f"'{kind}'" if " " < kind < "\x7f" else f"'\\x{ord(kind):x}'"

def _any__pow__(a: Any, b: Any) -> Any:
    if (own := a.__pow__(b)) is not None or (own := b.__rpow__(a)) is not None:
        return own
    return _power(a, b, "** or pow()")

def _any__ipow__(a: Any, b: Any) -> Any:
    if (own := a.__ipow__(b)) is not None:
        return own
    if (own := a.__pow__(b)) is not None or (own := b.__rpow__(a)) is not None:
        return own
    return _power(a, b, "**=")

def _power(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, int) and isinstance(b, int):
        if int(b) < 0:
            return float(a) ** int(b)
        return int(a) ** int(b)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return float(a) ** float(b)
    _no_operator(op, a, b)

def _any__matmul__(a: Any, b: Any) -> Any:
    if (own := a.__matmul__(b)) is not None or (own := b.__rmatmul__(a)) is not None:
        return own
    _no_operator("@", a, b)

def _any__imatmul__(a: Any, b: Any) -> Any:
    if (own := a.__imatmul__(b)) is not None:
        return own
    if (own := a.__matmul__(b)) is not None or (own := b.__rmatmul__(a)) is not None:
        return own
    _no_operator("@=", a, b)

def _any__and__(a: Any, b: Any) -> Any:
    if (own := a.__and__(b)) is not None or (own := b.__rand__(a)) is not None:
        return own
    return _bits(a, b, "&")

def _any__iand__(a: Any, b: Any) -> Any:
    if (own := a.__iand__(b)) is not None:
        return own
    if (own := a.__and__(b)) is not None or (own := b.__rand__(a)) is not None:
        return own
    return _bits(a, b, "&=")

def _any__or__(a: Any, b: Any) -> Any:
    if (own := a.__or__(b)) is not None or (own := b.__ror__(a)) is not None:
        return own
    if isinstance(a, dict) and isinstance(b, dict):
        return cast(dict[str, Any], a) | cast(dict[str, Any], b)
    return _bits(a, b, "|")

def _any__ior__(a: Any, b: Any) -> Any:
    if (own := a.__ior__(b)) is not None:
        return own
    if (own := a.__or__(b)) is not None or (own := b.__ror__(a)) is not None:
        return own
    if isinstance(a, dict):
        if isinstance(b, dict):
            _any_method_update(a, b)
            return a
        if not isinstance(b, (str, list, tuple)):
            raise TypeError(f"'{_shown(b)}' object is not iterable")
        for place, each in enumerate(b):
            pair = _same(each)
            if not isinstance(pair, (str, list, tuple, dict)):
                raise TypeError("object is not iterable")
            if len(pair) != 2:
                raise ValueError(
                    f"dictionary update sequence element #{place} has length {len(pair)}; 2 is required"
                )
            key, value = _same(pair)
            _any__setitem__(a, key, value)
        return a
    return _bits(a, b, "|=")

def _any__xor__(a: Any, b: Any) -> Any:
    if (own := a.__xor__(b)) is not None or (own := b.__rxor__(a)) is not None:
        return own
    return _bits(a, b, "^")

def _any__ixor__(a: Any, b: Any) -> Any:
    if (own := a.__ixor__(b)) is not None:
        return own
    if (own := a.__xor__(b)) is not None or (own := b.__rxor__(a)) is not None:
        return own
    return _bits(a, b, "^=")

def _any__lshift__(a: Any, b: Any) -> Any:
    if (own := a.__lshift__(b)) is not None or (own := b.__rlshift__(a)) is not None:
        return own
    return _bits(a, b, "<<")

def _any__ilshift__(a: Any, b: Any) -> Any:
    if (own := a.__ilshift__(b)) is not None:
        return own
    if (own := a.__lshift__(b)) is not None or (own := b.__rlshift__(a)) is not None:
        return own
    return _bits(a, b, "<<=")

def _any__rshift__(a: Any, b: Any) -> Any:
    if (own := a.__rshift__(b)) is not None or (own := b.__rrshift__(a)) is not None:
        return own
    return _bits(a, b, ">>")

def _any__irshift__(a: Any, b: Any) -> Any:
    if (own := a.__irshift__(b)) is not None:
        return own
    if (own := a.__rshift__(b)) is not None or (own := b.__rrshift__(a)) is not None:
        return own
    return _bits(a, b, ">>=")

def _bits(a: Any, b: Any, op: str) -> Any:
    if isinstance(a, bool) and isinstance(b, bool) and op[0] in "&|^":
        return a & b if op[0] == "&" else a | b if op[0] == "|" else a ^ b
    if isinstance(a, int) and isinstance(b, int):
        x, y = int(a), int(b)
        if op[0] == "&":
            return x & y
        if op[0] == "|":
            return x | y
        if op[0] == "^":
            return x ^ y
        return x << y if op[0] == "<" else x >> y
    _no_operator(op, a, b)

def _any__neg__(x: Any) -> Any:
    if isinstance(x, (int, float)):
        return -x
    return x.__neg__()

def _any__pos__(x: Any) -> Any:
    if isinstance(x, (int, float)):
        return +x
    return x.__pos__()

def _any__invert__(x: Any) -> Any:
    if isinstance(x, int):
        return ~int(x)
    return x.__invert__()

def _any__abs__(x: Any) -> Any:
    if isinstance(x, (int, float)):
        return abs(x)
    return x.__abs__()

def _any__int__(x: Any) -> int:
    if isinstance(x, (int, float, str)):
        return int(x)
    return cast(int, x.__int__())

def _any__float__(x: Any) -> float:
    if isinstance(x, (int, float, str)):
        return float(x)
    return cast(float, x.__float__())

# The nearest number with zeros at the end, and the even one of two that are as near.
def _to_tens(x: int, digits: int) -> int:
    if digits >= 0:
        return x
    if digits < -18:
        return 0 if digits < -19 or -5 * 10 ** 18 <= x <= 5 * 10 ** 18 else 10 ** -digits
    unit = 10 ** -digits
    half, rest = unit // 2, x % unit
    low = x // unit
    return (low + 1 if rest > half or rest == half and low % 2 == 1 else low) * unit

def _any__round__(x: Any) -> int:
    if isinstance(x, (int, float)):
        return round(x)
    raise TypeError(f"type {_shown(x)} doesn't define __round__ method")

def _any__round__(x: Any, digits: Any) -> Any:
    if digits is None:
        return _any__round__(x)
    if isinstance(x, float):
        return round(x, _whole(digits))
    if isinstance(x, int):
        return _to_tens(int(x), _whole(digits))
    raise TypeError(f"type {_shown(x)} doesn't define __round__ method")

def _whole(x: Any) -> int:
    if isinstance(x, int):
        return int(x)
    raise TypeError(f"'{_shown(x)}' object cannot be interpreted as an integer")

def _any__lt__(a: Any, b: Any) -> bool:
    if (own := a.__lt__(b)) is not None or (own := b.__gt__(a)) is not None:
        return cast(bool, own)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a < b
    if isinstance(a, str) and isinstance(b, str):
        return a < b
    return _in_order(a, b, "<")

def _any__le__(a: Any, b: Any) -> bool:
    if (own := a.__le__(b)) is not None or (own := b.__ge__(a)) is not None:
        return cast(bool, own)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a <= b
    if isinstance(a, str) and isinstance(b, str):
        return a <= b
    return _in_order(a, b, "<=")

def _any__gt__(a: Any, b: Any) -> bool:
    if (own := a.__gt__(b)) is not None or (own := b.__lt__(a)) is not None:
        return cast(bool, own)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a > b
    if isinstance(a, str) and isinstance(b, str):
        return a > b
    return _in_order(a, b, ">")

def _any__ge__(a: Any, b: Any) -> bool:
    if (own := a.__ge__(b)) is not None or (own := b.__le__(a)) is not None:
        return cast(bool, own)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a >= b
    if isinstance(a, str) and isinstance(b, str):
        return a >= b
    return _in_order(a, b, ">=")

def _in_order(a: Any, b: Any, op: str) -> bool:
    if isinstance(a, list) and isinstance(b, list) or isinstance(a, tuple) and isinstance(b, tuple):
        # The first items that aren't equal decide.
        for place in range(min(len(a), len(b))):
            x: Any = a[place]
            y: Any = b[place]
            if x != y:
                return _any__lt__(x, y) if op == "<" else _any__le__(x, y) if op == "<=" else _any__gt__(x, y) if op == ">" else _any__ge__(x, y)
        left, right = len(a), len(b)
        return left < right if op == "<" else left <= right if op == "<=" else left > right if op == ">" else left >= right
    _refuse_later(a)
    _refuse_later(b)
    raise TypeError(f"'{op}' not supported between instances of '{_shown(a)}' and '{_shown(b)}'")

def _any__contains__(item: Any, whole: Any) -> bool:
    if isinstance(whole, str):
        if isinstance(item, str):
            return item in whole
        raise TypeError(f"'in <string>' requires string as left operand, not {_shown(item)}")
    if isinstance(whole, (dict, set)):
        if isinstance(item, (list, dict)) and _name(whole) in ("set", "frozenset"):
            _not_an_element(item)
        return item in whole
    if isinstance(whole, (list, tuple)):
        for each in whole:
            if each == item:
                return True
        return False
    return cast(bool, whole.__contains__(item))

def _not_a_key(key: Any) -> Never:
    raise TypeError(f"cannot use '{_shown_whole(key)}' as a dict key (unhashable type: '{_shown(key)}')")

def _not_an_element(key: Any) -> Never:
    raise TypeError(f"cannot use '{_shown_whole(key)}' as a set element (unhashable type: '{_shown(key)}')")

def _refuse_slice(key: Any) -> None:
    RefuseLater(_name(key) != "slice", "a `slice` as an index of an `Any` is not supported yet")

def _any__getitem__(whole: Any, key: Any) -> Any:
    if isinstance(whole, dict):
        return whole[key]
    if isinstance(whole, (list, tuple)):
        if isinstance(key, int):
            return whole[int(key)]
        _refuse_slice(key)
        raise TypeError(f"{_name(whole)} indices must be integers or slices, not {_shown(key)}")
    if isinstance(whole, str):
        if isinstance(key, int):
            return whole[int(key)]
        _refuse_slice(key)
        raise TypeError(f"string indices must be integers, not '{_shown(key)}'")
    return whole.__getitem__(key)

class _Slice:
    def __init__(self, start: Any, stop: Any, step: Any) -> None:
        self.start, self.stop, self.step = start, stop, step

    def __repr__(self) -> str:
        return f"slice({self.start!r}, {self.stop!r}, {self.step!r})"

def _any_slice(whole: Any, start: Any, stop: Any, step: Any) -> Any:
    if isinstance(whole, (str, list, tuple)):
        return whole[start:stop:step]
    if isinstance(whole, dict):
        # It could be a key, but nothing here has one like that.
        for part in (start, stop, step):
            if isinstance(part, (list, dict)):
                raise TypeError(f"cannot use 'slice' as a dict key (unhashable type: '{_shown(part)}')")
        raise KeyError(_Slice(start, stop, step))
    kind = _name(whole)
    has_no_items = kind in ("int", "float", "bool", "NoneType", "function")
    RefuseLater(has_no_items, "a slice of anything but a list, a tuple or a text is not supported yet for an `Any`")
    raise TypeError(f"'{kind}' object is not subscriptable")

def _no_bound(x: Any) -> Never:
    raise TypeError("slice indices must be integers or have an __index__ method")

def _any__setitem__(whole: Any, key: Any, value: Any) -> None:
    if isinstance(whole, dict):
        if isinstance(key, (list, dict)):
            _not_a_key(key)
        whole[_same(key)] = value
    elif isinstance(whole, list):
        if not isinstance(key, int):
            _refuse_slice(key)
            raise TypeError(f"list indices must be integers or slices, not {_shown(key)}")
        whole[int(key)] = value
    else:
        whole.__setitem__(key, value)

def _any__delitem__(whole: Any, key: Any) -> None:
    if isinstance(whole, dict):
        del whole[key]
    elif isinstance(whole, list):
        if not isinstance(key, int):
            _refuse_slice(key)
            raise TypeError(f"list indices must be integers or slices, not {_shown(key)}")
        del whole[int(key)]
    elif isinstance(whole, (str, tuple)) and isinstance(key, int):
        raise TypeError(f"'{_name(whole)}' object doesn't support item deletion")
    else:
        whole.__delitem__(key)

# Puts anything that has an order into one.
class _Ordered:
    def __init__(self, value: Any) -> None:
        self.value = value

    def __lt__(self, other: "_Ordered") -> bool:
        return _any__lt__(self.value, other.value)

    def __gt__(self, other: "_Ordered") -> bool:
        return _any__gt__(self.value, other.value)

def _ordered(value: Any) -> _Ordered:
    return _Ordered(value)

def _any_least(*values: Any) -> Any:
    return min(values, key=lambda x: _Ordered(x))

def _any_most(*values: Any) -> Any:
    return max(values, key=lambda x: _Ordered(x))

# Whole numbers first, then floats with what rounding loses, and then whatever has a `+`.
def _any_sum(items: Iterable[Any], start: Any = 0) -> Any:
    if isinstance(start, str):
        raise TypeError("sum() can't sum strings [use ''.join(seq) instead]")
    total: Any = start
    is_number = isinstance(start, (int, float))
    is_float = False
    high, lost = 0.0, 0.0
    if isinstance(start, float):
        high, is_float = start, True
    for x in items:
        if is_float and isinstance(x, (int, float)):
            more = float(x)
            next = high + more
            lost += high - next + more if abs(high) >= abs(more) else more - next + high
            high = next
            continue
        if is_float:
            total, is_float, is_number = _end_of_sum(high, lost), False, False
        total = _sum(total, x, "+")
        if is_number and isinstance(total, float):
            high, lost, is_float = total, 0.0, True
    return _end_of_sum(high, lost) if is_float else total

def _end_of_sum(high: float, lost: float) -> float:
    return high + lost if lost != 0.0 and lost - lost == 0.0 else high

def _any_method_join(between: str, items: Iterable[Any]) -> str:
    texts: list[str] = []
    odd: str | None = None
    for item in items:
        if isinstance(item, str):
            texts.append(item)
        elif odd is None:
            odd = f"sequence item {len(texts)}: expected str instance, {_shown(item)} found"
    if odd is not None:
        raise TypeError(odd)
    return between.join(texts)

def _any_joined(between: str, items: Any) -> str:
    if isinstance(items, (str, list, tuple, dict)):
        return _any_method_join(between, items)
    raise TypeError("can only join an iterable")

def _any_method_pop(x: Any) -> Any:
    if isinstance(x, list):
        return _any_method_pop(x, -1)
    if isinstance(x, dict):
        raise TypeError("pop expected at least 1 argument, got 0")
    _no_attribute(x, "pop")

def _any_method_pop(x: Any, key: Any) -> Any:
    if isinstance(x, list):
        place = _whole(key)
        if len(x) == 0:
            raise IndexError("pop from empty list")
        if not -len(x) <= place < len(x):
            raise IndexError("pop index out of range")
        last = x[place]
        del x[place]
        return last
    if isinstance(x, dict):
        if len(x) == 0:
            raise KeyError(key)
        found = x[key]
        del x[key]
        return found
    _no_attribute(x, "pop")

def _any_method_pop(x: Any, key: Any, default: Any) -> Any:
    if isinstance(x, dict):
        if len(x) == 0 or key not in x:
            return default
        found = x[key]
        del x[key]
        return found
    if isinstance(x, list):
        raise TypeError("pop expected at most 1 argument, got 2")
    _no_attribute(x, "pop")

def _any_method_popitem(x: Any) -> Any:
    if isinstance(x, dict):
        for each in reversed(list(x)):
            key = _same(each)
            found = x[key]
            del x[key]
            return key, found
        raise KeyError("popitem(): dictionary is empty")
    _no_attribute(x, "popitem")

def _any_method_setdefault(x: Any, key: Any) -> Any:
    return _any_method_setdefault(x, key, None)

def _any_method_setdefault(x: Any, key: Any, default: Any) -> Any:
    if isinstance(x, dict):
        if key not in x:
            _any__setitem__(x, key, default)
        return x[key]
    _no_attribute(x, "setdefault")

def _any_method_update(x: Any, more: Any) -> None:
    if not isinstance(x, dict):
        _no_attribute(x, "update")
    RefuseLater(isinstance(more, dict), "`update` with anything but a dictionary is not supported yet for an `Any`")
    if isinstance(more, dict):
        for each in more:
            key = _same(each)
            _any__setitem__(x, key, more[key])

def _any_method_append(x: Any, item: Any) -> None:
    if isinstance(x, list):
        x.append(item)
    else:
        _no_attribute(x, "append")

def _any_method_extend(x: Any, items: Any) -> None:
    if not isinstance(x, list):
        _no_attribute(x, "extend")
    for item in list(items):
        _any_method_append(x, item)

def _any_method_insert(x: Any, place: Any, item: Any) -> None:
    if isinstance(x, list):
        at = _whole(place)
        at = max(at + len(x), 0) if at < 0 else min(at, len(x))
        x.append(item)
        for each in range(len(x) - 1, at, -1):
            x[each] = x[each - 1]
        x[at] = item
    else:
        _no_attribute(x, "insert")

def _any_method_remove(x: Any, item: Any) -> None:
    if isinstance(x, list):
        for place, each in enumerate(x):
            if each == item:
                del x[place]
                return
        raise ValueError("list.remove(x): x not in list")
    _no_attribute(x, "remove")

def _any_method_reverse(x: Any) -> None:
    if isinstance(x, list):
        for low in range(len(x) // 2):
            high = len(x) - 1 - low
            x[low], x[high] = x[high], x[low]
    else:
        _no_attribute(x, "reverse")

def _any_method_get(x: Any, key: Any) -> Any:
    return _any_method_get(x, key, None)

def _any_method_get(x: Any, key: Any, default: Any) -> Any:
    if isinstance(x, dict):
        return x[key] if key in x else default
    _no_attribute(x, "get")

def _any_method_copy(x: Any) -> Any:
    if isinstance(x, list):
        same: list[Any] = [*x]
        return same
    if isinstance(x, dict):
        return _as_dict(x, "copy")
    _no_attribute(x, "copy")

def _any_method_clear(x: Any) -> None:
    if isinstance(x, list):
        while len(x) > 0:
            del x[-1]
    elif isinstance(x, dict):
        for each in list(x):
            del x[_same(each)]
    else:
        _no_attribute(x, "clear")

def _any_method_index(x: Any, item: Any) -> int:
    if isinstance(x, str):
        if isinstance(item, str):
            return x.index(item)
        raise TypeError(f"index() argument 1 must be str, not {_name_or_none(item)}")
    if isinstance(x, (list, tuple)):
        for place, each in enumerate(x):
            if each == item:
                return place
        raise ValueError(f"{_name(x)}.index(x): x not in {_name(x)}")
    _no_attribute(x, "index")

def _name_or_none(x: Any) -> str:
    return "None" if x is None else _shown(x)

def _any_method_count(x: Any, item: Any) -> int:
    if isinstance(x, str):
        if isinstance(item, str):
            return x.count(item)
        raise TypeError(f"count() argument 1 must be str, not {_name_or_none(item)}")
    if isinstance(x, (list, tuple)):
        count = 0
        for each in x:
            if each == item:
                count += 1
        return count
    _no_attribute(x, "count")

# What is wrong with a format is known by its parts: the letter, the sign, `#`, `,` or `_`, `=`
# and `.`, with a `-` for each one that isn't there.
def _no_format(x: Any, parts: str) -> Never:
    kind, sign, form, group, align, digits = tuple(parts)
    if isinstance(x, (str, int, float)):
        if kind == "-":
            kind = "s" if isinstance(x, str) else "d"
        if group == "," and kind in "sboxXc" or group == "_" and kind in "sc":
            raise ValueError(f"Cannot specify '{group}' with '{kind}'.")
        if isinstance(x, str) and kind == "s":
            if sign == " ":
                raise ValueError("Space not allowed in string format specifier")
            if sign != "-":
                raise ValueError("Sign not allowed in string format specifier")
            if form == "#":
                raise ValueError("Alternate form (#) not allowed in string format specifier")
            raise ValueError("'=' alignment not allowed in string format specifier")
        if isinstance(x, int) and kind in "bcdoxX":
            if digits == ".":
                raise ValueError("Precision not allowed in integer format specifier")
            if sign != "-":
                raise ValueError("Sign not allowed with integer format specifier 'c'")
            raise ValueError("Alternate form (#) not allowed with integer format specifier 'c'")
        raise ValueError(f"Unknown format code '{kind}' for object of type '{_name(x)}'")
    # Its class could have a `__format__`, or be based on one that does.
    RefuseLater(_is_simple(x) or isinstance(x, (tuple, dict)), "a format for an object in an `Any` is not supported yet")
    raise TypeError(f"unsupported format string passed to {_shown(x)}.__format__")

# Python asks these numbers for a format or a `float`, and nothing here does.
def _refuse_number(x: Any) -> None:
    RefuseLater(_name(x) not in ("Decimal", "Fraction"), "a format for this number in an `Any` is not supported yet")

def _as_dict(x: Any, name: str) -> dict[str, Any]:
    if isinstance(x, dict):
        same: dict[str, Any] = {}
        for each in x:
            key = _same(each)
            same[cast(str, key)] = x[key]
        return same
    _no_attribute(x, name)

def _any_mapping(x: Any) -> dict[str, Any]:
    if isinstance(x, dict):
        return _as_dict(x, "keys")
    if isinstance(x, _Entries):
        return _any_dict(x._as_any())
    RefuseLater(_is_simple(x), "`**` with this value of an `Any` is not supported yet")
    raise TypeError(f"'{_shown_whole(x)}' object is not a mapping")

# `isinstance` with this asks for the classes that are below `dict` in Python, and not here.
class _Entries:
    def _as_any(self) -> Any:
        return None

def _any_dict(x: Any) -> dict[str, Any]:
    if isinstance(x, dict):
        return _as_dict(x, "keys")
    if isinstance(x, _Entries):
        return _any_dict(x._as_any())
    RefuseLater(_is_simple(x) and not isinstance(x, (str, list)), "`dict` of an `Any` that isn't one is not supported yet")
    raise TypeError(f"'{_shown(x)}' object is not iterable")

# Whether it is neither an object of an own class nor something that only looks like that here.
def _is_simple(x: Any) -> bool:
    return x is None or isinstance(x, (int, float, str, list))

def _no_items(x: Any) -> Never:
    _refuse_later(x)
    raise TypeError(f"'{_shown(x)}' object is not iterable")

def _no_way_back(x: Any) -> Never:
    if _name(x) not in ("set", "frozenset"):
        _refuse_later(x)
    raise TypeError(f"'{_shown(x)}' object is not reversible")

def _no_parts(x: Any) -> Never:
    _refuse_later(x)
    raise TypeError(f"cannot unpack non-iterable {_shown(x)} object")

def _no_exception(x: Any) -> Never:
    RefuseLater(_name(x) != "type", "raising a class that is an `Any` is not supported yet")
    raise TypeError("exceptions must derive from BaseException")

def _no_cause(x: Any) -> Never:
    RefuseLater(_name(x) != "type", "a class that is an `Any` as the cause of an exception is not supported yet")
    raise TypeError("exception causes must derive from BaseException")

def _no_length(x: Any) -> Never:
    _refuse_later(x)
    raise TypeError(f"object of type '{_shown(x)}' has no len()")

def _no_attribute(x: Any, name: str) -> Never:
    if name[:2] == "__":
        _no_special(x, name)
    _refuse_known(x, name)
    # A method asks its function, which is what the message names.
    kind = "function" if _name(x) == "method" else _shown(x)
    raise AttributeError(f"'{kind}' object has no attribute '{name}'")

# The same if some class with a `__getattr__` could be meant, too.
def _unsure_attribute(x: Any, name: str) -> Never:
    built_in = ("NoneType", "bool", "int", "float", "complex", "str", "bytes", "bytearray", "list", "tuple", "dict", "set", "frozenset")
    RefuseLater(_name(x) in built_in, "an attribute that `__getattr__` may give for an `Any` is not supported yet")
    _no_attribute(x, name)

# The same for `__wrapped__` in a program with `@wraps`, as nothing tells such a function from the others.
def _unsure_wrapped(x: Any, name: str) -> Never:
    is_function = _name(x) in ("function", "method")
    RefuseLater(not is_function, "`__wrapped__` of a function that is an `Any` is not supported yet")
    _no_attribute(x, name)

# What every object has.
_OF_OBJECTS = (
    "__class__", "__delattr__", "__dir__", "__doc__", "__eq__", "__format__", "__ge__", "__getattribute__",
    "__getstate__", "__gt__", "__hash__", "__init__", "__init_subclass__", "__le__", "__lt__", "__ne__", "__new__",
    "__reduce__", "__reduce_ex__", "__repr__", "__setattr__", "__sizeof__", "__str__", "__subclasshook__",
)

_OF_FUNCTIONS = (
    "__annotate__", "__annotations__", "__builtins__", "__call__", "__closure__", "__code__", "__defaults__", "__dict__",
    "__get__", "__globals__", "__kwdefaults__", "__module__", "__name__", "__qualname__", "__type_params__",
)

_METHODS_OF_BYTES = (
    "capitalize", "center", "count", "decode", "endswith", "expandtabs", "find", "fromhex", "hex", "index", "isalnum",
    "isalpha", "isascii", "isdigit", "islower", "isspace", "istitle", "isupper", "join", "ljust", "lower", "lstrip",
    "maketrans", "partition", "removeprefix", "removesuffix", "replace", "rfind", "rindex", "rjust", "rpartition",
    "rsplit", "rstrip", "split", "splitlines", "startswith", "strip", "swapcase", "title", "translate", "upper", "zfill",
)

# These have such an attribute in Python, so an `AttributeError` would be wrong.
def _refuse_known(x: Any, name: str) -> None:
    match _name(x):
        case "type":
            there = True
        case "dict":
            there = name in ("fromkeys", "pop", "popitem", "setdefault", "update", "clear", "copy", "get")
        case "list":
            there = name in ("append", "extend", "insert", "pop", "remove", "reverse", "sort", "clear", "copy")
        case "set":
            there = name not in ("append", "extend", "insert", "get", "items", "keys", "values", "sort", "index", "count")
        case "int" | "bool":
            there = name in ("real", "imag", "numerator", "denominator", "conjugate", "to_bytes", "from_bytes")
        case "float":
            there = name in ("real", "imag", "conjugate", "hex", "fromhex", "is_integer", "as_integer_ratio")
        case "bytes" | "bytearray":
            there = name in _METHODS_OF_BYTES
        case "function":
            there = name in _OF_FUNCTIONS
        case "method":
            there = name in _OF_FUNCTIONS or name in ("__func__", "__self__")
        case "builtin_function_or_method":
            there = name in ("__call__", "__module__", "__name__", "__qualname__", "__self__", "__text_signature__")
        case "str" | "tuple" | "NoneType":
            there = False
        case _:
            # An object knows the module of its class, except for some of those that Python has in C.
            lacks = ("_contextvars.", "collections.OrderedDict", "datetime.", "string.", "types.", "weakref.")
            there = name == "__module__" and type(x).__module__ != "builtins" and not _shown(x).startswith(lacks)
    RefuseLater(not there and name not in _OF_OBJECTS, "this attribute of a value that is an `Any` is not supported yet")

def _no_special(x: Any, name: str) -> None:
    kind = _shown(x)
    _refuse_later(x)
    match name:
        case "__neg__":
            raise TypeError(f"bad operand type for unary -: '{kind}'")
        case "__pos__":
            raise TypeError(f"bad operand type for unary +: '{kind}'")
        case "__invert__":
            raise TypeError(f"bad operand type for unary ~: '{kind}'")
        case "__abs__":
            raise TypeError(f"bad operand type for abs(): '{kind}'")
        case "__int__":
            wants = "a string, a bytes-like object or a real number"
            raise TypeError(f"int() argument must be {wants}, not '{kind}'")
        case "__float__":
            raise TypeError(f"float() argument must be a string or a real number, not '{kind}'")
        case "__contains__":
            raise TypeError(f"argument of type '{kind}' is not a container or iterable")
        case "__getitem__":
            RefuseLater(kind != "type", "an item of a class that is an `Any` is not supported yet")
            raise TypeError(f"'{kind}' object is not subscriptable")
        case "__setitem__":
            raise TypeError(f"'{kind}' object does not support item assignment")
        case "__delitem__":
            raise TypeError(f"'{kind}' object does not support item deletion")
        case _:
            pass
