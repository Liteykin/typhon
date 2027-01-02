# What `bytes` and `bytearray` can do, and how text and numbers become bytes. The compiler finds
# `data.find(...)` under `_bytes_find`, and `text.encode()` under `_str_encode`.
from typing import Iterable

def RefuseValue(allowed: bool, text: str) -> None: ...
def MathExponent(x: float) -> int: ...
def MathMantissa(x: float) -> float: ...
def MathScale(x: float, power: int) -> float: ...

# The UTF-8 of a text, or one byte for each character, which must be below 256 then.
def BytesOf(text: str, is_utf8: int) -> bytes: ...
# The other direction. UTF-8 must be right.
def BytesText[B: (bytes, bytearray)](data: B, start: int, end: int, is_utf8: int) -> str: ...
# All that is in a `bytearray`, which is empty after that.
def BytesViews(data: bytearray, change: int) -> int: ...
def BytesTaken(data: bytearray) -> bytes: ...
# Where the first byte is that isn't UTF-8, or how many there are.
def BytesFault[B: (bytes, bytearray)](data: B, start: int) -> int: ...
# Where the first or the last equal part between two places starts, or -1.
def BytesFind[B: (bytes, bytearray)](data: B, part: bytes, start: int, end: int, is_last: int) -> int: ...

# All other encodings, by the numbers that they have for the runtime.
def CodecNumber(name: str) -> int: ...
def CodecEncode(text: str, codec: int, errors: str) -> bytes: ...
def CodecDecode[B: (bytes, bytearray)](data: B, codec: int, errors: str) -> str: ...
# What is wrong and where, or an empty text.
def CodecUnfit(text: str, codec: int) -> str: ...
def CodecWrong[B: (bytes, bytearray)](data: B, codec: int) -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def LettersOf[D: (bytes, bytearray)](data: D, alphabet: bytes, is_padded: int) -> bytes: ...
def LettersHex[D: (bytes, bytearray)](data: D) -> str: ...
def LettersReadHex(data: bytes, start: int, to: bytearray, at: int) -> int: ...
def LettersWrap(text: bytes, first: int, width: int, end: int) -> bytes: ...

def _codec(name: str, coder: str) -> int:
    if name in ("utf-8", "utf8", "UTF-8"):
        return 0
    if name == "ascii":
        return 1
    codec = CodecNumber(name)
    if codec == -1:
        raise LookupError("unknown encoding: " + name)
    if codec == -2:
        raise LookupError(f"'{name}' is not a text encoding; use codecs.{coder}() to handle arbitrary codecs")
    return codec

# What to do about errors, if it isn't one of those that go on.
def _check_handler(errors: str) -> None:
    is_known = errors in ("namereplace", "surrogateescape", "surrogatepass")
    RefuseLater(not is_known, "`errors` with a name or a surrogate for each letter is not supported yet")
    if errors != "strict":
        raise LookupError(f"unknown error handler name '{errors}'")

def _encode_other(text: str, codec: int, errors: str) -> bytes:
    if errors not in ("ignore", "replace", "backslashreplace", "xmlcharrefreplace"):
        unfit = CodecUnfit(text, codec)
        if unfit:
            _check_handler(errors)
            start, end = unfit.split(" ")
            raise _encode_error("charmap", text, int(start), int(end), "character maps to <undefined>")
    return CodecEncode(text, codec, errors)

def _decode_other[B: (bytes, bytearray)](data: B, codec: int, errors: str) -> str:
    if errors not in ("ignore", "replace", "backslashreplace"):
        wrong = CodecWrong(data, codec)
        if wrong:
            _check_decoding(errors)
            start, end, name, why = wrong.split(" ", 3)
            raise _decode_error(name, bytes(data), int(start), int(end), why)
    return CodecDecode(data, codec, errors)

def _check_decoding(errors: str) -> None:
    if errors == "xmlcharrefreplace":
        raise TypeError("don't know how to handle UnicodeDecodeError in error callback")
    _check_handler(errors)

def _str_encode(text: str, encoding: str = "utf-8", errors: str = "strict") -> bytes:
    codec = _codec(encoding, "encode")
    if codec > 3:
        return _encode_other(text, codec, errors)
    if codec == 0 or text.isascii() and codec != 3:
        return BytesOf(text, 1)
    if codec == 3:
        return BytesOf("\ufeff" + text, 1)
    limit = 128 if codec == 1 else 256
    parts: list[str] = []
    for place, letter in enumerate(text):
        code = ord(letter)
        if code < limit:
            parts.append(letter)
        elif errors == "strict":
            end = place + 1
            while end < len(text) and ord(text[end]) >= limit:
                end += 1
            name = "ascii" if codec == 1 else "latin-1"
            raise _encode_error(name, text, place, end, f"ordinal not in range({limit})")
        elif errors == "replace":
            parts.append("?")
        elif errors == "backslashreplace":
            parts.append(ascii(letter)[1:-1])
        elif errors == "xmlcharrefreplace":
            parts.append(f"&#{code};")
        elif errors != "ignore":
            _check_handler(errors)
    return BytesOf("".join(parts), 0)

def _bytes_decode[B: (bytes, bytearray)](data: B, encoding: str = "utf-8", errors: str = "strict") -> str:
    codec = _codec(encoding, "decode")
    if codec > 3:
        return _decode_other(data, codec, errors)
    size = len(data)
    if codec == 2:
        return BytesText(data, 0, size, 0)
    start = 0
    if codec == 3:
        start = 3 if data[:3] == b"\xef\xbb\xbf" else 0
    wrong = _beyond_ascii(data, start) if codec == 1 else BytesFault(data, start)
    if wrong == size:
        return BytesText(data, start, size, 1)
    parts: list[str] = []
    while wrong < size:
        parts.append(BytesText(data, start, wrong, 1))
        count, why = 1, "ordinal not in range(128)"
        if codec != 1:
            count, why = _wrong_letter(data, wrong)
        if errors == "strict":
            raise _decode_error("ascii" if codec == 1 else "utf-8", bytes(data), wrong, wrong + count, why)
        elif errors == "replace":
            parts.append("\ufffd")
        elif errors == "backslashreplace":
            for byte in data[wrong:wrong + count]:
                parts.append(f"\\x{byte:02x}")
        elif errors != "ignore":
            _check_decoding(errors)
        start = wrong + count
        wrong = _beyond_ascii(data, start) if codec == 1 else BytesFault(data, start)
    parts.append(BytesText(data, start, size, 1))
    return "".join(parts)

# `UnicodeDecodeError(...)` and the like. In here, they take their text after their arguments.
def _decode_error(encoding: str, object: bytes, start: int, end: int, reason: str, /) -> UnicodeDecodeError:
    what = f"byte 0x{object[start]:02x} in position {start}"
    if end != start + 1:
        what = f"bytes in position {start}-{end - 1}"
    text = f"'{encoding}' codec can't decode {what}: {reason}"
    return UnicodeDecodeError(encoding, object, start, end, reason, text)

def _encode_error(encoding: str, object: str, start: int, end: int, reason: str, /) -> UnicodeEncodeError:
    text = f"'{encoding}' codec can't encode {_characters(object, start, end)}: {reason}"
    return UnicodeEncodeError(encoding, object, start, end, reason, text)

def _translate_error(object: str, start: int, end: int, reason: str, /) -> UnicodeTranslateError:
    text = f"can't translate {_characters(object, start, end)}: {reason}"
    return UnicodeTranslateError(object, start, end, reason, text)

# The first text that `repr` has written here, or the letters with the numbers of the first bytes.
def _unquoted(shown: str) -> str:
    text = ""
    at = 1
    while at < len(shown) and shown[at] != shown[0]:
        letter = shown[at]
        if letter == "\\":
            at += 1
            letter = shown[at]
            size = {"x": 2, "u": 4, "U": 8}.get(letter, 0)
            if size > 0:
                letter = chr(int(shown[at + 1:at + 1 + size], 16))
                at += size
            else:
                letter = {"n": "\n", "r": "\r", "t": "\t"}.get(letter, letter)
        text += letter
        at += 1
    return text

# `error.object`. An error only keeps how its arguments look.
def _decode_object(error: UnicodeDecodeError) -> bytes:
    args = error._args or ""
    RefuseLater(args != "", "`object` of an error like this one is not supported yet")
    return BytesOf(_unquoted(args.partition(", b")[2]), 0)

def _encode_object(error: UnicodeEncodeError) -> str:
    args = error._args or ""
    RefuseLater(args != "", "`object` of an error like this one is not supported yet")
    return _unquoted(args.partition(", ")[2])

def _translate_object(error: UnicodeTranslateError) -> str:
    return _unquoted(error._args or "")

def _characters(text: str, start: int, end: int) -> str:
    if end != start + 1:
        return f"characters in position {start}-{end - 1}"
    code = ord(text[start])
    number = f"x{code:02x}" if code < 0x100 else f"u{code:04x}" if code < 0x10000 else f"U{code:08x}"
    return f"character '\\{number}' in position {start}"

def _beyond_ascii[B: (bytes, bytearray)](data: B, start: int) -> int:
    for place in range(start, len(data)):
        if data[place] >= 128:
            return place
    return len(data)

# How many bytes from here on are the start of a character without its end, and what is wrong.
def _wrong_letter[B: (bytes, bytearray)](data: B, place: int) -> tuple[int, str]:
    first = data[place]
    if first < 0xC2 or first > 0xF4:
        return 1, "invalid start byte"
    needed = 1 if first < 0xE0 else 2 if first < 0xF0 else 3
    low = {0xE0: 0xA0, 0xF0: 0x90}.get(first, 0x80)
    high = {0xED: 0x9F, 0xF4: 0x8F}.get(first, 0xBF)
    for count in range(1, needed + 1):
        if place + count >= len(data):
            return count, "unexpected end of data"
        if not low <= data[place + count] <= high:
            return count, "invalid continuation byte"
        low, high = 0x80, 0xBF
    return needed, "invalid continuation byte"

def _new_bytes(source: int) -> bytes:
    RefuseValue(source >= 0, "negative count")
    return b"\0" * source

def _new_bytes(source: str, encoding: str, errors: str = "strict") -> bytes:
    return _str_encode(source, encoding, errors)

def _new_bytearray(source: int) -> bytearray:
    RefuseValue(source >= 0, "negative count")
    return bytearray(b"\0") * source

def _new_bytearray(source: str, encoding: str, errors: str = "strict") -> bytearray:
    return bytearray(_str_encode(source, encoding, errors))

# Only ASCII can be a digit, and Python says that before anything else.
def _ascii_of(string: str) -> bytes:
    if not string.isascii():
        place = [letter > "\x7f" for letter in string].index(True)
        raise ValueError(f"non-hexadecimal number found in fromhex() arg at position {place}")
    return BytesOf(string, 1)

def _bytes_fromhex(string: str, /) -> bytes:
    return _from_digits(_ascii_of(string))

def _bytes_fromhex(string: bytes, /) -> bytes:
    return _from_digits(string)

def _from_digits(digits: bytes) -> bytes:
    data = bytearray(len(digits) // 2)
    place = size = 0
    while place < len(digits):
        if digits[place] in b" \t\n\r\f\v":
            place += 1
            continue
        whole = LettersReadHex(digits, place, data, size)
        if whole == 0:
            place += digits[place] in b"0123456789abcdefABCDEF"
            if place == len(digits):
                raise ValueError("fromhex() arg must contain an even number of hexadecimal digits")
            raise ValueError(f"non-hexadecimal number found in fromhex() arg at position {place}")
        place += whole
        size += whole // 2
    del data[size:]
    return BytesTaken(data)

def _bytearray___setitem__(self: bytearray, key: int, value: int, /) -> None:
    self[key] = value

def _bytearray___delitem__(self: bytearray, key: int, /) -> None:
    del self[key]

def _bytearray___iadd__(self: bytearray, value: bytes, /) -> bytearray:
    self += value
    return self

def _bytearray___imul__(self: bytearray, value: int, /) -> bytearray:
    self *= value
    return self

def _bytearray_fromhex(string: str, /) -> bytearray:
    return bytearray(_from_digits(_ascii_of(string)))

def _bytearray_fromhex(string: bytes, /) -> bytearray:
    return bytearray(_from_digits(string))

def _bytearray_resize(data: bytearray, size: int, /) -> None:
    if size < 0:
        raise ValueError(f"Can only resize to positive sizes, got {size}")
    if size < len(data):
        del data[size:]
    else:
        data.extend(bytes(size - len(data)))

def _bytearray_take_bytes(data: bytearray, n: int | None = None, /) -> bytes:
    size = len(data)
    count = size if n is None else n + size if n < 0 else n
    if not 0 <= count <= size:
        raise IndexError(f"can't take {count} bytes outside size {size}")
    if BytesViews(data, 0) > 0:
        raise BufferError("Existing exports of data: object cannot be re-sized")
    if count == size:
        return BytesTaken(data)
    taken = bytes(data[:count])
    del data[:count]
    return taken

# `int` and `float` of bytes. The checker calls them.
def _whole_of[B: (bytes, bytearray)](data: B, base: int = 10) -> int:
    RefuseValue(base == 0 or 2 <= base <= 36, "int() base must be >= 2 and <= 36, or 0")
    size = len(data)
    if _beyond_ascii(data, 0) == size:
        try:
            return int(BytesText(data, 0, size, 1), base)
        except ValueError:
            pass
    raise ValueError(f"invalid literal for int() with base {base}: {repr(bytes(data[:200]))[:200]}")

def _real_of[B: (bytes, bytearray)](data: B) -> float:
    size = len(data)
    if _beyond_ascii(data, 0) == size:
        try:
            return float(BytesText(data, 0, size, 1))
        except ValueError:
            pass
    raise ValueError(f"could not convert string to float: {data!r}")

def _bytes_maketrans(frm: bytes, to: bytes, /) -> bytes:
    RefuseValue(len(frm) == len(to), "maketrans arguments must have same length")
    table = bytearray(range(256))
    for one, other in zip(frm, to):
        table[one] = other
    return bytes(table)

# What a method makes of `bytes` is `bytes` again.
def _same_kind(like: bytes, data: bytearray) -> bytes:
    return bytes(data)

def _same_kind(like: bytearray, data: bytearray) -> bytearray:
    return data

def _int_to_bytes(number: int, length: int = 1, byteorder: str = "big", *, signed: bool = False) -> bytes:
    RefuseValue(byteorder in ("little", "big"), "byteorder must be either 'little' or 'big'")
    RefuseValue(length >= 0, "length cannot be negative")
    if number < 0 and not signed:
        raise OverflowError("can't convert negative int to unsigned")
    data = _new_bytearray(length)
    rest = number
    for place in range(length):
        data[place if byteorder == "little" else length - 1 - place] = rest & 255
        rest >>= 8
    is_below = signed and length > 0 and data[length - 1 if byteorder == "little" else 0] >= 128
    if rest != (-1 if is_below else 0):
        raise OverflowError("int too big to convert")
    return bytes(data)

def _int_from_bytes(bytes: Iterable[int], byteorder: str = "big", *, signed: bool = False) -> int:
    RefuseValue(byteorder in ("little", "big"), "byteorder must be either 'little' or 'big'")
    number = 0
    data = list(bytes)
    for byte in data if byteorder == "big" else data[::-1]:
        RefuseValue(0 <= byte < 256, "bytes must be in range(0, 256)")
        number = number << 8 | byte
    is_below = signed and data and data[0 if byteorder == "big" else -1] >= 128
    return number - (1 << 8 * len(data)) if is_below else number

def _int_as_integer_ratio(number: int) -> tuple[int, int]:
    return number, 1

def _int_conjugate(number: int) -> int:
    return number

def _float_conjugate(x: float) -> float:
    return x

def _float_as_integer_ratio(x: float) -> tuple[int, int]:
    if x != x:
        raise ValueError("cannot convert NaN to integer ratio")
    if x - x != 0.0:
        raise OverflowError("cannot convert Infinity to integer ratio")
    # Without the zeros at its end, no smaller numbers would do.
    whole, power = int(MathMantissa(x) * 2.0 ** 53), MathExponent(x) - 53
    while whole % 2 == 0 and power < 0:
        whole >>= 1
        power += 1
    return (whole << power, 1) if power >= 0 else (whole, 1 << -power)

def _float_hex(x: float) -> str:
    if x - x != 0.0:
        return str(x)
    sign = "-" if str(x).startswith("-") else ""
    if x == 0.0:
        return sign + "0x0.0p+0"
    # The smallest numbers have no 1 in front.
    power = max(MathExponent(x) - 1, -1022)
    whole = int(MathScale(abs(x), 52 - power))
    return f"{sign}0x{whole >> 52}.{whole & (1 << 52) - 1:013x}p{power:+d}"

def _float_from_number(number: float, /) -> float:
    return number

def _float_from_number(number: int, /) -> float:
    return float(number)

def _float_fromhex(string: str, /) -> float:
    text = string.strip().lower()
    sign = -1.0 if text.startswith("-") else 1.0
    text = text[1:] if text.startswith(("-", "+")) else text
    if text in ("inf", "infinity", "nan"):
        return sign * float(text)
    digits, _, power = text.removeprefix("0x").partition("p")
    front, dot, back = digits.partition(".")
    all = front + back
    count = power[1:] if power.startswith(("-", "+")) else power
    has_power = "p" in text
    is_right = all != "" and all.strip("0123456789abcdef") == "" and count.strip("0123456789") == ""
    RefuseValue(is_right and has_power == (count != ""), "invalid hexadecimal floating-point string")
    whole = int(all, 16)
    if whole == 0:
        return sign * 0.0
    exponent = (int(power) if has_power else 0) - 4 * len(back)
    size = whole.bit_length()
    # A float has 53 bits, or fewer if it is very small.
    more = size - min(53, size + exponent + 1074)
    if more > size:
        return sign * 0.0
    if more > 0:
        half = 1 << more - 1
        rest = whole & (half << 1) - 1
        whole >>= more
        whole += rest > half or rest == half and whole & 1 == 1
        exponent += more
    if whole.bit_length() + exponent > 1024:
        raise OverflowError("hexadecimal value too large to represent as a float")
    return sign * MathScale(float(whole), exponent)

# The first and the last place that `start` and `end` mean.
def _between(start: int | None, end: int | None, size: int) -> tuple[int, int]:
    low = 0 if start is None else start
    high = size if end is None else end
    return max(low + size, 0) if low < 0 else low, max(high + size, 0) if high < 0 else min(high, size)

def _one(byte: int) -> bytes:
    RefuseValue(0 <= byte < 256, "byte must be in range(0, 256)")
    return bytes([byte])

def _bytes_find[B: (bytes, bytearray)](
    data: B, sub: bytes, start: int | None = None, end: int | None = None, /
) -> int:
    low, high = _between(start, end, len(data))
    return BytesFind(data, sub, low, high, 0)

def _bytes_find[B: (bytes, bytearray)](
    data: B, sub: int, start: int | None = None, end: int | None = None, /
) -> int:
    return _bytes_find(data, _one(sub), start, end)

def _bytes_rfind[B: (bytes, bytearray)](
    data: B, sub: bytes, start: int | None = None, end: int | None = None, /
) -> int:
    low, high = _between(start, end, len(data))
    return BytesFind(data, sub, low, high, 1)

def _bytes_rfind[B: (bytes, bytearray)](
    data: B, sub: int, start: int | None = None, end: int | None = None, /
) -> int:
    return _bytes_rfind(data, _one(sub), start, end)

def _bytes_index[B: (bytes, bytearray), S: (bytes, int)](
    data: B, sub: S, start: int | None = None, end: int | None = None, /
) -> int:
    place = _bytes_find(data, sub, start, end)
    RefuseValue(place >= 0, "subsection not found")
    return place

def _bytes_rindex[B: (bytes, bytearray), S: (bytes, int)](
    data: B, sub: S, start: int | None = None, end: int | None = None, /
) -> int:
    place = _bytes_rfind(data, sub, start, end)
    RefuseValue(place >= 0, "subsection not found")
    return place

def _bytes_count[B: (bytes, bytearray)](
    data: B, sub: bytes, start: int | None = None, end: int | None = None, /
) -> int:
    low, high = _between(start, end, len(data))
    if len(sub) == 0:
        return max(high - low + 1, 0)
    count = 0
    place = BytesFind(data, sub, low, high, 0)
    while place >= 0:
        count += 1
        place = BytesFind(data, sub, place + len(sub), high, 0)
    return count

def _bytes_count[B: (bytes, bytearray)](
    data: B, sub: int, start: int | None = None, end: int | None = None, /
) -> int:
    return _bytes_count(data, _one(sub), start, end)

def _bytes_startswith[B: (bytes, bytearray)](
    data: B, prefix: bytes, start: int | None = None, end: int | None = None, /
) -> bool:
    low, high = _between(start, end, len(data))
    return low + len(prefix) <= high and BytesFind(data, prefix, low, low + len(prefix), 0) == low

def _bytes_startswith[B: (bytes, bytearray)](
    data: B, prefix: tuple[bytes, ...], start: int | None = None, end: int | None = None, /
) -> bool:
    return any(_bytes_startswith(data, one, start, end) for one in prefix)

def _bytes_endswith[B: (bytes, bytearray)](
    data: B, suffix: bytes, start: int | None = None, end: int | None = None, /
) -> bool:
    low, high = _between(start, end, len(data))
    return low + len(suffix) <= high and BytesFind(data, suffix, high - len(suffix), high, 0) >= 0

def _bytes_endswith[B: (bytes, bytearray)](
    data: B, suffix: tuple[bytes, ...], start: int | None = None, end: int | None = None, /
) -> bool:
    return any(_bytes_endswith(data, one, start, end) for one in suffix)

def _bytes_removeprefix[B: (bytes, bytearray)](data: B, prefix: bytes, /) -> B:
    return data[len(prefix):] if _bytes_startswith(data, prefix) else data[:]

def _bytes_removesuffix[B: (bytes, bytearray)](data: B, suffix: bytes, /) -> B:
    return data[:len(data) - len(suffix)] if _bytes_endswith(data, suffix) else data[:]

def _is_space(byte: int) -> bool:
    return byte == 32 or 9 <= byte <= 13

def _bytes_split[B: (bytes, bytearray)](data: B, sep: bytes | None = None, maxsplit: int = -1) -> list[B]:
    if sep is None:
        return _split_at_spaces(data, maxsplit)
    RefuseValue(len(sep) > 0, "empty separator")
    parts: list[B] = []
    start = 0
    while maxsplit != 0:
        place = BytesFind(data, sep, start, len(data), 0)
        if place < 0:
            break
        parts.append(data[start:place])
        start = place + len(sep)
        maxsplit -= 1
    parts.append(data[start:])
    return parts

def _split_at_spaces[B: (bytes, bytearray)](data: B, maxsplit: int) -> list[B]:
    parts: list[B] = []
    size, place = len(data), 0
    while True:
        while place < size and _is_space(data[place]):
            place += 1
        if place == size:
            return parts
        if maxsplit == 0:
            parts.append(data[place:])
            return parts
        start = place
        while place < size and not _is_space(data[place]):
            place += 1
        parts.append(data[start:place])
        maxsplit -= 1

def _bytes_rsplit[B: (bytes, bytearray)](data: B, sep: bytes | None = None, maxsplit: int = -1) -> list[B]:
    if sep is None:
        return _rsplit_at_spaces(data, maxsplit)
    RefuseValue(len(sep) > 0, "empty separator")
    parts: list[B] = []
    end = len(data)
    while maxsplit != 0:
        place = BytesFind(data, sep, 0, end, 1)
        if place < 0:
            break
        parts.append(data[place + len(sep):end])
        end = place
        maxsplit -= 1
    parts.append(data[:end])
    parts.reverse()
    return parts

def _rsplit_at_spaces[B: (bytes, bytearray)](data: B, maxsplit: int) -> list[B]:
    parts: list[B] = []
    place = len(data)
    while True:
        while place > 0 and _is_space(data[place - 1]):
            place -= 1
        if place == 0:
            break
        if maxsplit == 0:
            parts.append(data[:place])
            break
        end = place
        while place > 0 and not _is_space(data[place - 1]):
            place -= 1
        parts.append(data[place:end])
        maxsplit -= 1
    parts.reverse()
    return parts

def _bytes_splitlines[B: (bytes, bytearray)](data: B, keepends: bool = False) -> list[B]:
    parts: list[B] = []
    size, start = len(data), 0
    while start < size:
        end = start
        while end < size and data[end] != 10 and data[end] != 13:
            end += 1
        after = end
        if after < size:
            after += 2 if data[after:after + 2] == b"\r\n" else 1
        parts.append(data[start:after if keepends else end])
        start = after
    return parts

def _bytes_partition[B: (bytes, bytearray)](data: B, sep: bytes, /) -> tuple[B, B, B]:
    RefuseValue(len(sep) > 0, "empty separator")
    place = BytesFind(data, sep, 0, len(data), 0)
    if place < 0:
        return data[:], data[:0], data[:0]
    return data[:place], data[place:place + len(sep)], data[place + len(sep):]

def _bytes_rpartition[B: (bytes, bytearray)](data: B, sep: bytes, /) -> tuple[B, B, B]:
    RefuseValue(len(sep) > 0, "empty separator")
    place = BytesFind(data, sep, 0, len(data), 1)
    if place < 0:
        return data[:0], data[:0], data[:]
    return data[:place], data[place:place + len(sep)], data[place + len(sep):]

def _bytes_join[B: (bytes, bytearray), P: (bytes, bytearray)](data: B, iterable_of_bytes: Iterable[P], /) -> B:
    all = bytearray()
    is_first = True
    for part in iterable_of_bytes:
        if not is_first:
            all += data
        is_first = False
        all += part
    return _same_kind(data, all)

def _bytes_replace[B: (bytes, bytearray)](data: B, old: bytes, new: bytes, count: int = -1, /) -> B:
    all = bytearray()
    size, start = len(data), 0
    if len(old) == 0:
        for place in range(size + 1):
            if count != 0:
                all += new
                count -= 1
            all += data[place:place + 1]
        return _same_kind(data, all)
    while count != 0:
        place = BytesFind(data, old, start, size, 0)
        if place < 0:
            break
        all += data[start:place]
        all += new
        start = place + len(old)
        count -= 1
    all += data[start:]
    return _same_kind(data, all)

def _bytes_translate[B: (bytes, bytearray)](data: B, table: bytes | None, /, delete: bytes = b"") -> B:
    RefuseValue(table is None or len(table) == 256, "translation table must be 256 characters long")
    all = bytearray()
    for byte in data:
        if len(delete) == 0 or byte not in delete:
            all.append(byte if table is None else table[byte])
    return _same_kind(data, all)

def _strip[B: (bytes, bytearray)](data: B, chars: bytes | None, at_start: bool, at_end: bool) -> B:
    low, high = 0, len(data)
    while at_start and low < high and (_is_space(data[low]) if chars is None else data[low] in chars):
        low += 1
    while at_end and low < high and (_is_space(data[high - 1]) if chars is None else data[high - 1] in chars):
        high -= 1
    return data[low:high]

def _bytes_strip[B: (bytes, bytearray)](data: B, bytes: bytes | None = None, /) -> B:
    return _strip(data, bytes, True, True)

def _bytes_lstrip[B: (bytes, bytearray)](data: B, bytes: bytes | None = None, /) -> B:
    return _strip(data, bytes, True, False)

def _bytes_rstrip[B: (bytes, bytearray)](data: B, bytes: bytes | None = None, /) -> B:
    return _strip(data, bytes, False, True)

def _fill(method: str, letter: bytes, count: int) -> bytes:
    if len(letter) != 1:
        wanted = f"{method}(): argument 2 must be a byte string of length 1"
        raise TypeError(f"{wanted}, not a bytes object of length {len(letter)}")
    return letter * count

def _bytes_ljust[B: (bytes, bytearray)](data: B, width: int, fillchar: bytes = b" ", /) -> B:
    return data + _fill("ljust", fillchar, width - len(data))

def _bytes_rjust[B: (bytes, bytearray)](data: B, width: int, fillchar: bytes = b" ", /) -> B:
    return data[:0] + _fill("rjust", fillchar, width - len(data)) + data

def _bytes_center[B: (bytes, bytearray)](data: B, width: int, fillchar: bytes = b" ", /) -> B:
    missing = max(width - len(data), 0)
    left = missing // 2 + (missing & width & 1)
    return data[:0] + _fill("center", fillchar, left) + data + fillchar * (missing - left)

def _bytes_zfill[B: (bytes, bytearray)](data: B, width: int, /) -> B:
    signs = 1 if data[:1] == b"+" or data[:1] == b"-" else 0
    return data[:signs] + b"0" * (width - len(data)) + data[signs:]

def _bytes_expandtabs[B: (bytes, bytearray)](data: B, tabsize: int = 8) -> B:
    all = bytearray()
    column = 0
    for byte in data:
        if byte == 9:
            count = tabsize - column % tabsize if tabsize > 0 else 0
            all += b" " * count
            column += count
        else:
            all.append(byte)
            column = 0 if byte == 10 or byte == 13 else column + 1
    return _same_kind(data, all)

def _is_upper(byte: int) -> bool:
    return 65 <= byte <= 90

def _is_lower(byte: int) -> bool:
    return 97 <= byte <= 122

def _is_letter(byte: int) -> bool:
    return 97 <= byte | 32 <= 122

def _is_digit(byte: int) -> bool:
    return 48 <= byte <= 57

def _bytes_upper[B: (bytes, bytearray)](data: B) -> B:
    return _same_kind(data, bytearray([byte - 32 if _is_lower(byte) else byte for byte in data]))

def _bytes_lower[B: (bytes, bytearray)](data: B) -> B:
    return _same_kind(data, bytearray([byte + 32 if _is_upper(byte) else byte for byte in data]))

def _bytes_swapcase[B: (bytes, bytearray)](data: B) -> B:
    return _same_kind(data, bytearray([byte ^ 32 if _is_letter(byte) else byte for byte in data]))

def _bytes_capitalize[B: (bytes, bytearray)](data: B) -> B:
    return _bytes_upper(data[:1]) + _bytes_lower(data[1:])

def _bytes_title[B: (bytes, bytearray)](data: B) -> B:
    all = bytearray(data)
    is_first = True
    for place, byte in enumerate(data):
        if _is_upper(byte) and not is_first or _is_lower(byte) and is_first:
            all[place] = byte ^ 32
        is_first = not _is_letter(byte)
    return _same_kind(data, all)

def _bytes_isalpha[B: (bytes, bytearray)](data: B) -> bool:
    return len(data) > 0 and all(_is_letter(byte) for byte in data)

def _bytes_isdigit[B: (bytes, bytearray)](data: B) -> bool:
    return len(data) > 0 and all(_is_digit(byte) for byte in data)

def _bytes_isalnum[B: (bytes, bytearray)](data: B) -> bool:
    return len(data) > 0 and all(_is_letter(byte) or _is_digit(byte) for byte in data)

def _bytes_isspace[B: (bytes, bytearray)](data: B) -> bool:
    return len(data) > 0 and all(_is_space(byte) for byte in data)

def _bytes_isascii[B: (bytes, bytearray)](data: B) -> bool:
    return all(byte < 128 for byte in data)

def _bytes_isupper[B: (bytes, bytearray)](data: B) -> bool:
    return any(_is_upper(byte) for byte in data) and not any(_is_lower(byte) for byte in data)

def _bytes_islower[B: (bytes, bytearray)](data: B) -> bool:
    return any(_is_lower(byte) for byte in data) and not any(_is_upper(byte) for byte in data)

def _bytes_istitle[B: (bytes, bytearray)](data: B) -> bool:
    is_inside, has_any = False, False
    for byte in data:
        if _is_upper(byte) and is_inside or _is_lower(byte) and not is_inside:
            return False
        is_inside = _is_letter(byte)
        has_any = has_any or is_inside
    return has_any

def _bytes_hex[B: (bytes, bytearray)](data: B) -> str:
    return LettersHex(data)

def _bytes_hex[B: (bytes, bytearray)](data: B, sep: str | bytes, bytes_per_sep: int = 1) -> str:
    digits = _bytes_grouped(data, sep, bytes_per_sep, 127)
    return BytesText(digits, 0, len(digits), 1)

# Two digits for each byte, with a letter between the groups.
def _bytes_grouped[B: (bytes, bytearray)](data: B, sep: str | bytes, bytes_per_sep: int, last: int) -> bytes:
    RefuseValue(len(sep) == 1, "sep must be length 1.")
    letter = ord(sep) if isinstance(sep, str) else sep[0]
    RefuseValue(letter <= last, "sep must be ASCII.")
    digits = LettersOf(data, b"0123456789abcdef", 0)
    width = 2 * abs(bytes_per_sep)
    if not 0 < width < len(digits):
        return digits
    # The groups start at the end, or at the start for a number below zero.
    first = len(digits) % width if bytes_per_sep > 0 else 0
    return LettersWrap(digits, first or width, width, letter)

def _str_maketrans(x: str, y: str, /) -> dict[int, int]:
    RefuseValue(len(x) == len(y), "the first two maketrans arguments must have equal length")
    return {ord(one): ord(other) for one, other in zip(x, y)}

def _str_maketrans(x: str, y: str, z: str, /) -> dict[int, int | None]:
    RefuseValue(len(x) == len(y), "the first two maketrans arguments must have equal length")
    table: dict[int, int | None] = {}
    for one, other in zip(x, y):
        table[ord(one)] = ord(other)
    for letter in z:
        table[ord(letter)] = None
    return table

def _str_maketrans[T](x: dict[str, T], /) -> dict[int, T]:
    table: dict[int, T] = {}
    for letter, value in x.items():
        RefuseValue(len(letter) == 1, "string keys in translatetable must be of length 1")
        table[ord(letter)] = value
    return table

def _str_maketrans[T](x: dict[int, T], /) -> dict[int, T]:
    return dict(x)

def _translated(new: str) -> str:
    return new

def _translated(new: str | None) -> str:
    return "" if new is None else new

def _translated(new: int) -> str:
    RefuseValue(0 <= new < 0x110000, "character mapping must be in range(0x110000)")
    return chr(new)

def _translated(new: int | None) -> str:
    return "" if new is None else _translated(new)

def _translated(new: int | str) -> str:
    return _translated(new) if isinstance(new, int) else new

def _translated(new: int | str | None) -> str:
    return "" if new is None else _translated(new) if isinstance(new, int) else new

def _str_translate[T](text: str, table: dict[int, T], /) -> str:
    return "".join([_translated(table[ord(letter)]) if ord(letter) in table else letter for letter in text])
