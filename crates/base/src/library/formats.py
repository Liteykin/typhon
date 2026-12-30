# Formats that a program only knows while it runs, for values of any type.
from typing import final

def RefuseLater(allowed: bool, text: str) -> None: ...

def _kind_of(value: object) -> str:
    return "NoneType" if value is None else type(value).__name__

def _size_in(digits: str) -> int:
    size = int(digits)
    if size > 9223372036854775807:
        raise ValueError("Too many decimal digits in format string")
    return size

@final
class _Spec:
    def __init__(self, spec: str, kind: str) -> None:
        self.fill = ""
        self.align = ""
        self.sign = ""
        self.width = 0
        self.grouping = ""
        self.precision = -1
        self.kind = ""
        at, size = 0, len(spec)
        if size > 1 and spec[1] in "<>=^":
            self.fill, self.align = spec[0], spec[1]
            at = 2
        elif size > 0 and spec[0] in "<>=^":
            self.align = spec[0]
            at = 1
        if at < size and spec[at] in "+- ":
            self.sign = spec[at]
            at += 1
        self.has_no_minus = at < size and spec[at] == "z"
        at += self.has_no_minus
        self.is_alternate = at < size and spec[at] == "#"
        at += self.is_alternate
        self.has_zeros = self.fill == "" and at < size and spec[at] == "0"
        if self.has_zeros:
            self.fill = "0"
            if self.align == "":
                self.align = "<" if kind == "str" else "="
        start = at
        while at < size and "0" <= spec[at] <= "9":
            at += 1
        if at > start:
            self.width = _size_in(spec[start:at])
        if at < size and spec[at] in ",_":
            self.grouping = spec[at]
            at += 1
            if at < size and spec[at] in ",_" and spec[at] != self.grouping:
                raise ValueError("Cannot specify both ',' and '_'.")
        if at < size and spec[at] == ".":
            start = at + 1
            at = start
            while at < size and "0" <= spec[at] <= "9":
                at += 1
            if at == start:
                raise ValueError("Format specifier missing precision")
            self.precision = _size_in(spec[start:at])
            RefuseLater(at == size or spec[at] not in ",_", "separators behind the point are not supported yet here")
        if size - at > 1:
            raise ValueError(f"Invalid format specifier '{spec}' for object of type '{kind}'")
        self.kind = spec[at] if at < size else "s" if kind == "str" else ""
        if self.grouping == "," and self.kind not in ("", *"defgEG%F") or (
            self.grouping == "_" and self.kind not in ("", *"defgEG%FboxX")
        ):
            raise ValueError(f"Cannot specify '{self.grouping}' with '{self.kind}'.")

    def pad(self, text: str, usual: str) -> str:
        missing = self.width - len(text)
        if missing <= 0:
            return text
        fill, align = self.fill or " ", self.align or usual
        before = 0 if align == "<" else missing // 2 if align == "^" else missing
        return fill * before + text + fill * (missing - before)

    # Puts a number together from its sign, what comes in front of the digits, and the rest.
    def number(self, is_below: bool, prefix: str, digits: str, rest: str) -> str:
        sign = "-" if is_below else "" if self.sign == "-" else self.sign
        size = 4 if self.kind in ("b", "o", "x", "X") else 3
        room = self.width - len(sign) - len(prefix) - len(rest)
        is_inside = self.align == "="
        if self.grouping:
            if is_inside and self.fill == "0":
                while len(digits) + (len(digits) - 1) // size < room:
                    digits = "0" + digits
            first = (len(digits) - 1) % size + 1
            groups = [digits[:first]]
            for at in range(first, len(digits), size):
                groups.append(digits[at:at + size])
            digits = self.grouping.join(groups)
        if is_inside:
            return sign + prefix + (self.fill or " ") * (room - len(digits)) + digits + rest
        return self.pad(sign + prefix + digits + rest, ">")

def _unknown_code(kind: str, of: str) -> ValueError:
    shown = kind if "!" <= kind <= "~" else f"\\x{ord(kind):x}"
    return ValueError(f"Unknown format code '{shown}' for object of type '{of}'")

def _format_int(value: int, text: str, of: str) -> str:
    spec = _Spec(text, of)
    kind = spec.kind
    if kind in ("e", "E", "f", "F", "g", "G", "%"):
        return _with_point(float(value), spec)
    if kind not in ("", "d", "n", "b", "o", "x", "X", "c"):
        raise _unknown_code(kind, of)
    if spec.precision >= 0:
        raise ValueError("Precision not allowed in integer format specifier")
    if spec.has_no_minus:
        raise ValueError("Negative zero coercion (z) not allowed in integer format specifier")
    if kind == "c":
        if spec.sign:
            raise ValueError("Sign not allowed with integer format specifier 'c'")
        if spec.is_alternate:
            raise ValueError("Alternate form (#) not allowed with integer format specifier 'c'")
        if not 0 <= value < 0x110000:
            raise OverflowError("%c arg not in range(0x110000)")
        return spec.pad(chr(value), ">")
    size, prefix = abs(value), ""
    if kind == "x":
        digits, prefix = f"{size:x}", "0x"
    elif kind == "X":
        digits, prefix = f"{size:X}", "0X"
    elif kind == "o":
        digits, prefix = f"{size:o}", "0o"
    elif kind == "b":
        digits, prefix = f"{size:b}", "0b"
    else:
        digits = str(size)
    return spec.number(value < 0, prefix if spec.is_alternate else "", digits, "")

def _with_point(value: float, spec: _Spec) -> str:
    kind, precision = spec.kind, spec.precision
    if precision > 2147483647:
        raise ValueError("precision too big")
    size = abs(value)
    if kind == "" and precision < 0:
        digits = repr(size)
        if spec.is_alternate and "." not in digits:
            digits = digits.replace("e", ".e")
    else:
        precision = 6 if precision < 0 else precision
        digits = _digits(size, kind or "r", precision, spec.is_alternate)
    is_below = str(value).startswith("-")
    if spec.has_no_minus and not any(["1" <= letter <= "9" for letter in digits.partition("e")[0]]):
        is_below = is_below and digits[0] in "in"
    whole = 0
    while whole < len(digits) and "0" <= digits[whole] <= "9":
        whole += 1
    if whole == 0:
        return spec.number(is_below, "", digits, "") if spec.grouping == "" else spec.pad(
            ("-" if is_below else spec.sign.strip("-")) + digits, ">"
        )
    return spec.number(is_below, "", digits[:whole], digits[whole:])

def _digits(size: float, kind: str, precision: int, is_alternate: bool) -> str:
    if kind in ("f", "F"):
        text = f"{size:#.{precision}f}" if is_alternate else f"{size:.{precision}f}"
    elif kind in ("e", "E"):
        text = f"{size:#.{precision}e}" if is_alternate else f"{size:.{precision}e}"
    elif kind in ("g", "G", "n"):
        text = f"{size:#.{precision}g}" if is_alternate else f"{size:.{precision}g}"
    elif kind == "%":
        text = f"{size:#.{precision}%}" if is_alternate else f"{size:.{precision}%}"
    elif kind == "r":
        text = f"{size:#.{precision}}" if is_alternate else f"{size:.{precision}}"
    else:
        raise _unknown_code(kind, "float")
    return text.upper() if kind in ("F", "E", "G") else text

def _format_str(value: str, text: str) -> str:
    spec = _Spec(text, "str")
    if spec.kind not in ("", "s"):
        raise _unknown_code(spec.kind, "str")
    if spec.sign:
        raise ValueError(f"{'Space' if spec.sign == ' ' else 'Sign'} not allowed in string format specifier")
    if spec.has_no_minus:
        raise ValueError("Negative zero coercion (z) not allowed in string format specifier")
    if spec.is_alternate:
        raise ValueError("Alternate form (#) not allowed in string format specifier")
    if spec.grouping:
        raise ValueError(f"Cannot specify '{spec.grouping}' with 's'.")
    if spec.align == "=":
        raise ValueError("'=' alignment not allowed in string format specifier")
    return spec.pad(value if spec.precision < 0 else value[:spec.precision], "<")

def _format_any(value: object, spec: str) -> str:
    if spec == "":
        return str(value)
    if isinstance(value, bool):
        return _format_int(int(value), spec, "bool")
    if isinstance(value, int):
        return _format_int(int(value), spec, "int")
    if isinstance(value, float):
        return _with_point(value, _Spec(spec, "float"))
    if isinstance(value, str):
        return _format_str(value, spec)
    kind = _kind_of(value)
    known = ("NoneType", "list", "dict", "set", "tuple", "bytes", "bytearray", "range", "frozenset")
    RefuseLater(kind in known, "a format for this kind of value is not supported yet here")
    raise TypeError(f"unsupported format string passed to {kind}.__format__")

def _percent(text: str, values: tuple[object, ...], names: dict[str, object] | None = None) -> str:
    pieces: list[str] = []
    at, size, used = 0, len(text), 0
    is_named = False
    while True:
        start = text.find("%", at)
        if start < 0:
            pieces.append(text[at:])
            break
        pieces.append(text[at:start])
        at = start + 1
        if text[at:at + 1] == "%":
            pieces.append("%")
            at += 1
            continue
        name: str | None = None
        if at < size and text[at] == "(":
            if names is None:
                raise TypeError("format requires a mapping, not tuple")
            depth, first = 1, at + 1
            at = first
            while at < size:
                depth += (text[at] == "(") - (text[at] == ")")
                if depth == 0:
                    break
                at += 1
            if depth != 0:
                raise ValueError(f"stray % or incomplete format key at position {start}")
            name = text[first:at]
            is_named = True
            at += 1
        elif is_named:
            raise ValueError(f"format requires a parenthesised mapping key at position {start}")
        flags = at
        while at < size and text[at] in "-+ #0":
            at += 1
        flags_end = at
        width, precision = 0, -1
        for part in range(2):
            if part == 1:
                if at == size or text[at] != ".":
                    break
                at += 1
                precision = 0
            what = "width" if part == 0 else "precision"
            most = 9223372036854775807 if part == 0 else 2147483647
            number = 0
            if at < size and text[at] == "*":
                at += 1
                if name is not None:
                    raise ValueError(f"* cannot be used with a parenthesised mapping key at position {start}")
                if used >= len(values):
                    raise TypeError(f"not enough arguments for format string (got {len(values)})")
                given = values[used]
                used += 1
                if not isinstance(given, int):
                    raise TypeError(f"{_argument(names, name, used)}: * requires int, not {_kind_of(given)}")
                number = int(given)
                if abs(number) > most:
                    raise OverflowError(f"{_argument(names, name, used)}: too big for {what}")
            else:
                first = at
                while at < size and "0" <= text[at] <= "9":
                    at += 1
                number = int(text[first:at] or "0")
                if number > most:
                    raise ValueError(f"{what} too big at position {start}")
            if part == 0:
                width = number
            else:
                precision = max(number, 0)
        if at < size and text[at] in "hlL":
            at += 1
        if at == size:
            raise ValueError(f"stray % at position {start}")
        value: object = None
        if name is not None and names is not None:
            if name not in names:
                raise KeyError(name)
            value = names[name]
        elif used < len(values):
            value = values[used]
            used += 1
        else:
            raise TypeError(f"not enough arguments for format string (got {len(values)})")
        kind = text[at]
        if kind not in "srcdiouxXaeEfFgG":
            if "a" <= kind.lower() <= "z" and kind.isascii():
                raise ValueError(f"unsupported format %{kind} at position {start}")
            shown = f"U+{ord(kind):04X}"
            if kind.isprintable():
                shown = f"'{kind}'" if kind.isascii() else f"'{kind}' ({shown})"
            raise ValueError(f"stray % at position {start} or unexpected format character {shown} at position {at}")
        at += 1
        given_flags = text[flags:flags_end]
        is_left = "-" in given_flags or width < 0
        try:
            result = _percent_one(value, kind, given_flags, precision, 0 if is_left else width)
        except _WrongValue as problem:
            told = f"{_argument(names, name, used)}: %{kind} {problem}"
            if problem.is_too_large:
                raise OverflowError(told) from None
            raise TypeError(told) from None
        pieces.append(result.ljust(abs(width)) if is_left else result.rjust(width))
    if used < len(values) and names is None:
        counts = f"(required {used}, got {len(values)})"
        raise TypeError(f"not all arguments converted during string formatting {counts}")
    return "".join(pieces)

def _argument(names: dict[str, object] | None, name: str | None, number: int) -> str:
    if name is not None:
        return f"format argument {name!r}"
    return f"format argument {number}" if names is None else "format argument"

class _WrongValue(Exception):
    def __init__(self, text: str, is_too_large: bool = False) -> None:
        super().__init__(text)
        self.is_too_large = is_too_large

def _percent_one(value: object, kind: str, flags: str, precision: int, width: int) -> str:
    if kind in ("s", "r", "a"):
        shown = str(value) if kind == "s" else repr(value) if kind == "r" else ascii(value)
        return shown if precision < 0 else shown[:precision]
    if kind == "c":
        if isinstance(value, int):
            code = int(value)
            if not 0 <= code < 0x110000:
                raise _WrongValue("argument not in range(0x110000)", True)
            return chr(code)
        wrong = _kind_of(value)
        if isinstance(value, str):
            if len(value) == 1:
                return value
            wrong = f"a string of length {len(value)}"
        raise _WrongValue(f"requires an integer or a unicode character, not {wrong}")
    is_below = False
    prefix = ""
    if kind in ("d", "i", "u", "o", "x", "X"):
        number = 0
        if isinstance(value, int) or isinstance(value, float) and kind in ("d", "i", "u"):
            number = int(value)
        else:
            wanted = "an integer" if kind in ("o", "x", "X") else "a real number"
            raise _WrongValue(f"requires {wanted}, not {_kind_of(value)}")
        is_below = number < 0
        number = abs(number)
        if kind == "x":
            digits = f"{number:x}"
        elif kind == "X":
            digits = f"{number:X}"
        else:
            digits = f"{number:o}" if kind == "o" else str(number)
        if "#" in flags and kind in ("x", "X", "o"):
            prefix = "0" + kind
        if precision > len(digits):
            digits = digits.zfill(precision)
    else:
        exact = 0.0
        if isinstance(value, float):
            exact = value
        elif isinstance(value, int):
            exact = float(value)
        else:
            raise _WrongValue(f"requires a real number, not {_kind_of(value)}")
        is_below = str(exact).startswith("-")
        digits = _digits(abs(exact), kind, 6 if precision < 0 else precision, "#" in flags)
    sign = "-" if is_below else "+" if "+" in flags else " " if " " in flags else ""
    if "0" in flags:
        digits = digits.zfill(width - len(sign) - len(prefix))
    return sign + prefix + digits

def _braces(text: str, names: dict[str, object]) -> str:
    pieces: list[str] = []
    at, size = 0, len(text)
    while at < size:
        letter = text[at]
        if letter not in "{}":
            start = at
            while at < size and text[at] not in "{}":
                at += 1
            pieces.append(text[start:at])
            continue
        if text[at + 1:at + 2] == letter:
            pieces.append(letter)
            at += 2
            continue
        if letter == "}":
            raise ValueError("Single '}' encountered in format string")
        if at + 1 == size:
            raise ValueError("Single '{' encountered in format string")
        start = at + 1
        depth = 1
        at = start
        while at < size and depth > 0:
            depth += (text[at] == "{") - (text[at] == "}")
            at += 1
        if depth > 0:
            raise ValueError("expected '}' before end of string")
        name, _, spec = text[start:at - 1].partition(":")
        RefuseLater("{" not in spec, "a format inside of a format is not supported yet here")
        name, has_way, way = name.partition("!")
        RefuseLater("." not in name and "[" not in name, "attributes and items in a format are not supported yet here")
        if name == "" or name.isdigit():
            raise IndexError(f"Replacement index {name or 0} out of range for positional args tuple")
        if name not in names:
            raise KeyError(name)
        value = names[name]
        if has_way:
            if way not in ("r", "s", "a"):
                raise ValueError(f"Unknown conversion specifier '{way}'")
            value = repr(value) if way == "r" else str(value) if way == "s" else ascii(value)
        pieces.append(_format_any(value, spec))
    return "".join(pieces)

def _dollars(text: str, names: dict[str, object], keeps_unknown: bool) -> str:
    pieces: list[str] = []
    at, size = 0, len(text)
    while True:
        start = text.find("$", at)
        if start < 0:
            pieces.append(text[at:])
            return "".join(pieces)
        pieces.append(text[at:start])
        at = start + 1
        if text[at:at + 1] == "$":
            pieces.append("$")
            at += 1
            continue
        has_braces = text[at:at + 1] == "{"
        first = at + has_braces
        end = first
        while end < size and (text[end].isalnum() or text[end] == "_") and text[end].isascii():
            end += 1
        is_name = end > first and not text[first].isdigit() and (not has_braces or text[end:end + 1] == "}")
        if not is_name:
            if not keeps_unknown:
                line = text.count("\n", 0, start) + 1
                column = start - text.rfind("\n", 0, start)
                raise ValueError(f"Invalid placeholder in string: line {line}, col {column}")
            pieces.append("$")
            continue
        name = text[first:end]
        at = end + has_braces
        if name in names:
            pieces.append(str(names[name]))
        elif keeps_unknown:
            pieces.append(text[start:at])
        else:
            raise KeyError(name)

# The names in `%(name)s`, and whether one of these is complete.
def _named_places(text: str) -> tuple[list[str], bool]:
    names: list[str] = []
    is_right = False
    at = text.find("%(")
    while at >= 0:
        end = text.find(")", at)
        if end < 0:
            break
        name = text[at + 2:end]
        names.append(name)
        end += 1
        while text[end:end + 1] in ("#", "0", "+", " ", "-"):
            end += 1
        while text[end:end + 1] in ("*", ".") or text[end:end + 1].isdigit():
            end += 1
        letter = text[end:end + 1]
        is_word = name != "" and all([part.isalnum() or part == "_" for part in name])
        is_right = is_right or is_word and letter != "" and letter in "diouxefgcrsaDIOUXEFGCRSA%"
        at = text.find("%(", at + 2)
    return names, is_right

def _names_in_braces(text: str) -> list[str]:
    names: list[str] = []
    at = text.find("{")
    while at >= 0:
        if text[at + 1:at + 2] == "{":
            at += 1
        else:
            end = at + 1
            while end < len(text) and text[end] not in "}:!":
                end += 1
            if end > at + 1:
                names.append(text[at + 1:end])
        at = text.find("{", at + 1)
    return names

# The names after `$`, and whether there is one without a name.
def _names_after_dollars(text: str) -> tuple[list[str], bool]:
    names: list[str] = []
    is_bare = False
    at = text.find("$")
    while at >= 0:
        first = at + 1
        if text[first:first + 1] == "$":
            at = text.find("$", first + 1)
            continue
        has_braces = text[first:first + 1] == "{"
        first += has_braces
        end = first
        while end < len(text) and (text[end].isalnum() or text[end] == "_") and text[end].isascii():
            end += 1
        if end > first and not text[first].isdigit() and (not has_braces or text[end] == "}"):
            names.append(text[first:end])
        else:
            is_bare = True
        at = text.find("$", at + 1)
    return names, is_bare
