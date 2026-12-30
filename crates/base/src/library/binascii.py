# Bytes as letters and back, and the checksums that go with some of the formats.
from builtins.bytes import _bytes_grouped
from typing import final

def RefuseLater(allowed: bool, text: str) -> None: ...
def Checksum[D: (bytes, bytearray)](kind: int, data: D, now: int) -> int: ...
def BytesTaken(data: bytearray) -> bytes: ...
def LettersOf[D: (bytes, bytearray)](data: D, alphabet: bytes, is_padded: int) -> bytes: ...
def LettersQuote(data: bytes, wanted: int) -> bytes: ...
def LettersUnquote(data: bytes, is_header: int) -> bytes: ...
def LettersOfAscii[D: (bytes, bytearray)](data: D, alphabet: bytes, folds: int) -> bytes: ...
def LettersPlaces(alphabet: bytes, is_long: int) -> bytes: ...
def LettersRead(base: int, data: bytes, start: int, places: bytes, to: bytearray, at: int) -> int: ...
def LettersReadHex(data: bytes, start: int, to: bytearray, at: int) -> int: ...
def LettersWrap(text: bytes, first: int, width: int, end: int) -> bytes: ...

@final
class Error(ValueError):
    __module__ = "binascii"

@final
class Incomplete(Exception):
    __module__ = "binascii"

BASE64_ALPHABET = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
URLSAFE_BASE64_ALPHABET = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
CRYPT_ALPHABET = b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
UU_ALPHABET = b" !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_"
BINHEX_ALPHABET = b"!\"#$%&'()*+,-012345689@ABCDEFGHIJKLMNPQRSTUVXYZ[`abcdefhijklmpqr"
BASE32_ALPHABET = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
BASE32HEX_ALPHABET = b"0123456789ABCDEFGHIJKLMNOPQRSTUV"
BASE85_ALPHABET = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!#$%&()*+-;<=>?@^_`{|}~"
Z85_ALPHABET = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#"
ASCII85_ALPHABET = b"!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstu"

def _from_text(data: bytes | bytearray | str) -> bytes:
    if isinstance(data, str):
        if not data.isascii():
            raise ValueError("string argument should contain only ASCII characters")
        return data.encode()
    return _as_bytes(data)

def _as_bytes(data: bytes | bytearray) -> bytes:
    return data if isinstance(data, bytes) else bytes(data)

def _check_alphabet(alphabet: bytes, base: int) -> None:
    if len(alphabet) != base:
        raise ValueError(f"alphabet must have length {base}")

# With the ends of lines after so many letters, but only between groups of them.
def _in_lines(text: bytes, wrapcol: int, group: int) -> bytes:
    if wrapcol < 0:
        raise ValueError("Cannot convert negative int")
    width = max(wrapcol // group, 1) * group
    return LettersWrap(text, width, width, 10) if wrapcol and len(text) > width else text

def b2a_base64(data: bytes | bytearray, /, *, padded: bool = True, wrapcol: int = 0, newline: bool = True,
               alphabet: bytes = BASE64_ALPHABET) -> bytes:
    _check_alphabet(alphabet, 64)
    text = _base64(data, padded, wrapcol, alphabet)
    return text + b"\n" if newline else text

# With an alphabet that has 64 letters.
def _base64(data: bytes | bytearray, padded: bool, wrapcol: int, alphabet: bytes) -> bytes:
    return _in_lines(LettersOf(_as_bytes(data), alphabet, int(padded)), wrapcol, 4)

def b2a_base32(data: bytes | bytearray, /, *, padded: bool = True, wrapcol: int = 0,
               alphabet: bytes = BASE32_ALPHABET) -> bytes:
    _check_alphabet(alphabet, 32)
    return _in_lines(LettersOf(_as_bytes(data), alphabet, int(padded)), wrapcol, 8)

def b2a_base85(data: bytes | bytearray, /, *, pad: bool = False, wrapcol: int = 0,
               alphabet: bytes = BASE85_ALPHABET) -> bytes:
    _check_alphabet(alphabet, 85)
    return _in_lines(LettersOf(_in_fours(data) if pad else _as_bytes(data), alphabet, 0), wrapcol, 5)

# With zeros up to the end of the last group.
def _in_fours(data: bytes | bytearray) -> bytes:
    data = _as_bytes(data)
    return data + bytes(-len(data) % 4) if len(data) % 4 else data

def b2a_ascii85(data: bytes | bytearray, /, *, foldspaces: bool = False, wrapcol: int = 0, pad: bool = False,
                adobe: bool = False) -> bytes:
    text = LettersOfAscii(_in_fours(data) if pad else _as_bytes(data), ASCII85_ALPHABET, int(foldspaces))
    if not adobe:
        return _in_lines(text, wrapcol, 1)
    if wrapcol > 0:
        wrapcol = max(wrapcol, 2)
    text = _in_lines(b"<~" + text, wrapcol, 1)
    # The end stays in one piece.
    last = (len(text) - 1) % (wrapcol + 1) + 1
    return text + (b"\n~>" if wrapcol and last + 2 > wrapcol else b"~>")

# Data with 5 or 6 bits in each letter.
def _of_bits(data: bytes, bits: int, alphabet: bytes, strict: bool, padded: bool, ignored: bytes,
             canonical: bool) -> bytes:
    _check_alphabet(alphabet, 1 << bits)
    # A `=` ends the data all the same.
    places = LettersPlaces(alphabet, int(len(data) > 1000 and 61 not in alphabet))
    if 61 in alphabet:
        places = places[:61] + b"\xFF" + places[62:]
    group = 4 if bits == 6 else 8
    result = bytearray((len(data) // group + 1) * bits * group // 8)
    # Of a group: how many letters there were, their bits, and the `=` after them.
    count, value, ends = 0, 0, 0
    at = size = total = 0
    while at < len(data):
        if count == 0 and ends == 0:
            whole = LettersRead(1 << bits, data, at, places, result, size)
            at += whole
            total += whole
            size += whole * bits // 8
            if at == len(data):
                break
        byte = data[at]
        at += 1
        if byte == 61 and padded:
            ends += 1
            if not strict or count * bits % 8 < bits and count > 0 and count + ends <= group or byte in ignored:
                continue
            if count > 0 and count * bits % 8 >= bits:
                break
            raise Error("Excess padding not allowed" if total > 0 else "Leading padding not allowed")
        place = places[byte]
        if place == 255:
            if not strict or byte in ignored:
                continue
            if byte == 61:
                raise Error("Padding not allowed")
            raise Error(f"Only base{1 << bits} data is allowed")
        if strict and ends > 0 and 61 not in ignored:
            raise Error("Excess data after padding" if count + ends >= group else "Discontinuous padding not allowed")
        if bits == 6:
            ends = 0
        total += 1
        value = (value << bits | place) & 0xFFFF
        count += 1
        # How many bits there are beyond the last whole byte.
        beyond = count * bits % 8
        if beyond < bits:
            result[size] = value >> beyond & 255
            size += 1
        if count == group:
            count = ends = 0
    if count > 0 and count * bits % 8 >= bits:
        which = "1" if bits == 6 else "1, 3, or 6"
        raise Error(f"Invalid base{1 << bits}-encoded string: number of data characters ({total}) "
                    f"cannot be {which} more than a multiple of {group}")
    if count > 0 and padded and count + ends < group:
        raise Error("Incorrect padding")
    if canonical and count > 0 and value & (1 << count * bits % 8) - 1:
        raise Error("Non-zero padding bits")
    del result[size:]
    return BytesTaken(result)

def a2b_base64(data: bytes | bytearray | str, /, *, strict_mode: bool | None = None, padded: bool = True,
               alphabet: bytes = BASE64_ALPHABET, ignorechars: bytes | None = None, canonical: bool = False) -> bytes:
    strict = ignorechars is not None if strict_mode is None else strict_mode
    return _of_bits(_from_text(data), 6, alphabet, strict, padded, ignorechars or b"", canonical)

def a2b_base32(data: bytes | bytearray | str, /, *, padded: bool = True, alphabet: bytes = BASE32_ALPHABET,
               ignorechars: bytes = b"", canonical: bool = False) -> bytes:
    return _of_bits(_from_text(data), 5, alphabet, True, padded, ignorechars, canonical)

# The bytes of a group of letters, by their places. The last one can be shorter.
def _of_85(parts: list[int], canonical: bool, name: str, where: str = "") -> bytes:
    value = 0
    for part in parts + [84] * (5 - len(parts)):
        value = value * 85 + part
    if value > 0xFFFFFFFF:
        raise Error(f"{name} overflow{where}")
    if len(parts) == 1:
        raise Error(f"Incomplete {name} group")
    found = value.to_bytes(4)[:len(parts) - 1]
    if canonical and LettersOf(found, bytes(range(85)), 0) != bytes(parts):
        raise Error("Non-zero padding bits")
    return found

def a2b_base85(data: bytes | bytearray | str, /, *, alphabet: bytes = BASE85_ALPHABET, ignorechars: bytes = b"",
               canonical: bool = False) -> bytes:
    text = _from_text(data)
    _check_alphabet(alphabet, 85)
    places = LettersPlaces(alphabet, 0)
    result = bytearray(len(text) // 5 * 4 + 4)
    parts: list[int] = []
    at = size = 0
    while at < len(text):
        if not parts:
            whole = LettersRead(85, text, at, places, result, size)
            at += whole
            size += whole // 5 * 4
            if at == len(text):
                break
        place = places[text[at]]
        if place != 255:
            parts.append(place)
        elif text[at] not in ignorechars:
            raise Error(f"bad Base85 character at position {at}")
        at += 1
        if len(parts) == 5:
            result[size:size + 4] = _of_85(parts, False, "Base85", f" in hunk starting at byte {(at - 1) // 5 * 5}")
            size += 4
            parts.clear()
    del result[size:]
    if parts:
        # As if the letters that are missing were there.
        at += 4 - len(parts)
        result += _of_85(parts, canonical, "Base85", f" in hunk starting at byte {at // 5 * 5}")
    return BytesTaken(result)

def a2b_ascii85(data: bytes | bytearray | str, /, *, foldspaces: bool = False, adobe: bool = False,
                ignorechars: bytes = b"", canonical: bool = False) -> bytes:
    text = _from_text(data)
    if adobe:
        if not text.endswith(b"~>"):
            raise Error("Ascii85 encoded byte sequences must end with b'~>'")
        text = text[2:-2] if text.startswith(b"<~") and len(text) > 3 else text[:-2]
    places = LettersPlaces(ASCII85_ALPHABET, 0)
    result = bytearray()
    room = bytearray(len(text) // 5 * 4)
    parts: list[int] = []
    at = 0
    while at < len(text):
        if not parts and not canonical:
            whole = LettersRead(85, text, at, places, room, 0)
            at += whole
            result += room[:whole // 5 * 4]
            if at == len(text):
                break
        byte = text[at]
        at += 1
        if places[byte] != 255:
            parts.append(places[byte])
            if len(parts) == 5:
                found = _of_85(parts, False, "Ascii85")
                if canonical and found == b"\0\0\0\0":
                    raise Error("Non-canonical encoding, use 'z' for all-zero groups")
                result += found
                parts.clear()
        elif byte == 122 or byte == 121 and foldspaces:
            if parts:
                raise Error(f"'{chr(byte)}' inside Ascii85 5-tuple")
            result += b"\0\0\0\0" if byte == 122 else b"    "
        elif byte not in ignorechars:
            raise Error(f"Non-Ascii85 digit found: {chr(byte)}")
    if parts:
        result += _of_85(parts, canonical, "Ascii85")
    return BytesTaken(result)

def hexlify(data: bytes | bytearray) -> bytes:
    return LettersOf(_as_bytes(data), b"0123456789abcdef", 0)

def hexlify(data: bytes | bytearray, sep: str | bytes, bytes_per_sep: int = 1) -> bytes:
    return _bytes_grouped(_as_bytes(data), sep, bytes_per_sep, 255)

def b2a_hex(data: bytes | bytearray) -> bytes:
    return hexlify(data)

def b2a_hex(data: bytes | bytearray, sep: str | bytes, bytes_per_sep: int = 1) -> bytes:
    return hexlify(data, sep, bytes_per_sep)

def _digit(byte: int) -> int:
    if 48 <= byte <= 57:
        return byte - 48
    byte |= 32
    if 97 <= byte <= 102:
        return byte - 87
    raise Error("Non-hexadecimal digit found")

def unhexlify(hexstr: bytes | bytearray | str, /, *, ignorechars: bytes = b"") -> bytes:
    data = _from_text(hexstr)
    result = bytearray(len(data) // 2)
    at = LettersReadHex(data, 0, result, 0)
    size, high = at // 2, -1
    while at < len(data):
        if data[at] not in ignorechars or data[at] in _DIGITS:
            digit = _digit(data[at])
            if high >= 0:
                result[size] = high << 4 | digit
                size, digit = size + 1, -1
            high = digit
        at += 1
        if high < 0:
            whole = LettersReadHex(data, at, result, size)
            at += whole
            size += whole // 2
    if high >= 0:
        raise Error("Odd number of hexadecimal digits")
    del result[size:]
    return BytesTaken(result)

def a2b_hex(hexstr: bytes | bytearray | str, /, *, ignorechars: bytes = b"") -> bytes:
    return unhexlify(hexstr, ignorechars=ignorechars)

def crc32(data: bytes | bytearray, crc: int = 0, /) -> int:
    return _checksum(0, data, crc & 0xFFFFFFFF)

def _checksum(kind: int, data: bytes | bytearray, now: int) -> int:
    return Checksum(kind, data, now) if isinstance(data, bytes) else Checksum(kind, data, now)

# The checksum of the old BinHex format.
def crc_hqx(data: bytes | bytearray, crc: int, /) -> int:
    return _checksum(3, data, crc & 0xFFFF)

def b2a_uu(data: bytes | bytearray, /, *, backtick: bool = False) -> bytes:
    if len(data) > 45:
        raise Error("At most 45 bytes at once")
    zero = 96 if backtick else 32
    line = bytearray([32 + len(data) if data else zero])
    for start in range(0, len(data), 3):
        group = int.from_bytes(bytes(data[start:start + 3]).ljust(3, b"\0"), "big")
        for shift in (18, 12, 6, 0):
            line.append(32 + (group >> shift & 63) if group >> shift & 63 else zero)
    line.append(10)
    return bytes(line)

def a2b_uu(data: bytes | bytearray | str, /) -> bytes:
    line = _from_text(data)
    if not line:
        raise Error("Missing length byte")
    size = line[0] - 32 & 63
    found = bytearray()
    at, bits, count = 1, 0, 0
    while len(found) < size:
        # Spaces at the end are often lost, and the bytes for them are zeros.
        byte = line[at] if at < len(line) else 32
        if byte == 10 or byte == 13:
            byte = 32
        if not 32 <= byte <= 96:
            raise Error("Illegal char")
        at += 1
        bits, count = bits << 6 | byte - 32 & 63, count + 6
        if count >= 8:
            count -= 8
            found.append(bits >> count & 255)
            bits &= (1 << count) - 1
    if any(byte not in b" `\r\n" for byte in line[at:]):
        raise Error("Trailing garbage")
    return bytes(found)

_DIGITS = b"0123456789ABCDEFabcdef"

def b2a_qp(data: bytes | bytearray, quotetabs: bool = False, istext: bool = True, header: bool = False) -> bytes:
    return LettersQuote(_as_bytes(data), int(quotetabs) | int(istext) << 1 | int(header) << 2)

def a2b_qp(data: bytes | bytearray | str, header: bool = False) -> bytes:
    return LettersUnquote(_from_text(data), int(header))
