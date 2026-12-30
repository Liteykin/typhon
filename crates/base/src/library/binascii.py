# Later: a2b_ascii85 a2b_base32 a2b_base85 b2a_ascii85 b2a_base32 b2a_base85 a2b_hex(ignorechars) b2a_base64(alphabet) b2a_base64(wrapcol) unhexlify(ignorechars)
from typing import final

@final
class Error(ValueError):
    __module__ = "binascii"

_BASE64 = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"

def _from_text(data: bytes | bytearray | str) -> bytes:
    if isinstance(data, str):
        if not data.isascii():
            raise ValueError("string argument should contain only ASCII characters")
        return data.encode()
    return bytes(data)

# Where each byte is in an alphabet, or 255.
def _places(alphabet: bytes) -> bytes:
    places = bytearray(256)
    for byte in range(256):
        places[byte] = 255
    for place, byte in enumerate(alphabet):
        places[byte] = place
    return bytes(places)

def _in_base64(data: bytes | bytearray, alphabet: bytes, padded: bool) -> bytearray:
    all, size = bytes(data), len(data)
    result = bytearray((size + 2) // 3 * 4)
    at = 0
    for start in range(0, size - 2, 3):
        three = all[start] << 16 | all[start + 1] << 8 | all[start + 2]
        result[at] = alphabet[three >> 18]
        result[at + 1] = alphabet[three >> 12 & 63]
        result[at + 2] = alphabet[three >> 6 & 63]
        result[at + 3] = alphabet[three & 63]
        at += 4
    left = size % 3
    if left > 0:
        three = all[size - left] << 16 | (all[size - 1] << 8 if left == 2 else 0)
        result[at] = alphabet[three >> 18]
        result[at + 1] = alphabet[three >> 12 & 63]
        result[at + 2] = alphabet[three >> 6 & 63] if left == 2 else 61
        result[at + 3] = 61
        if not padded:
            del result[at + left + 1:]
    return result

def b2a_base64(data: bytes | bytearray, /, *, newline: bool = True, padded: bool = True) -> bytes:
    result = _in_base64(data, _BASE64, padded)
    if newline:
        result.append(10)
    return bytes(result)

def _of_base64(data: bytes, alphabet: bytes, strict: bool, padded: bool) -> bytes:
    places = _places(alphabet)
    result = bytearray()
    # Of four characters: how many there were, their bits, and the `=` after them.
    count, bits, ends = 0, 0, 0
    total = 0
    for byte in data:
        if byte == 61 and padded:
            ends += 1
            if strict and count == 0:
                raise Error("Excess padding not allowed" if total > 0 else "Leading padding not allowed")
            if strict and count == 1:
                break
            if strict and count + ends > 4:
                raise Error("Excess padding not allowed")
            continue
        place = places[byte]
        if place == 255:
            if strict:
                raise Error("Only base64 data is allowed")
            continue
        if strict and ends > 0:
            raise Error("Excess data after padding" if count + ends >= 4 else "Discontinuous padding not allowed")
        ends = 0
        total += 1
        bits = (bits << 6 | place) & 0xFFFFFF
        count += 1
        if count > 1:
            result.append(bits >> 2 * (4 - count) & 255)
        if count == 4:
            count = 0
    if count == 1:
        raise Error(f"Invalid base64-encoded string: number of data characters ({total}) "
                    "cannot be 1 more than a multiple of 4")
    if count > 0 and padded and count + ends < 4:
        raise Error("Incorrect padding")
    return bytes(result)

def a2b_base64(data: bytes | bytearray | str, /, *, strict_mode: bool = False, padded: bool = True) -> bytes:
    return _of_base64(_from_text(data), _BASE64, strict_mode, padded)

def hexlify(data: bytes | bytearray, sep: str = "", bytes_per_sep: int = 1) -> bytes:
    return bytes(data).hex(sep, bytes_per_sep).encode()

def b2a_hex(data: bytes | bytearray, sep: str = "", bytes_per_sep: int = 1) -> bytes:
    return bytes(data).hex(sep, bytes_per_sep).encode()

def _digit(byte: int) -> int:
    if 48 <= byte <= 57:
        return byte - 48
    byte |= 32
    if 97 <= byte <= 102:
        return byte - 87
    raise Error("Non-hexadecimal digit found")

def unhexlify(hexstr: bytes | bytearray | str, /) -> bytes:
    data = _from_text(hexstr)
    if len(data) % 2 == 1:
        raise Error("Odd number of hexadecimal digits")
    result = bytearray(len(data) // 2)
    for place in range(len(result)):
        result[place] = _digit(data[2 * place]) << 4 | _digit(data[2 * place + 1])
    return bytes(result)

def a2b_hex(hexstr: bytes | bytearray | str, /) -> bytes:
    return unhexlify(hexstr)

def _crc_table() -> list[int]:
    table: list[int] = []
    for value in range(256):
        for _ in range(8):
            value = value >> 1 ^ (0xEDB88320 if value & 1 else 0)
        table.append(value)
    return table

_CRC = _crc_table()

def crc32(data: bytes | bytearray, crc: int = 0, /) -> int:
    crc = ~crc & 0xFFFFFFFF
    for byte in bytes(data):
        crc = crc >> 8 ^ _CRC[(crc ^ byte) & 255]
    return crc ^ 0xFFFFFFFF

# The remainder for the polynomial of the old BinHex format, 0x1021.
def crc_hqx(data: bytes | bytearray, crc: int, /) -> int:
    crc &= 0xFFFF
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = (crc << 1 ^ 0x1021) & 0xFFFF if crc & 0x8000 else crc << 1
    return crc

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

_HEX = b"0123456789ABCDEF"
_DIGITS = b"0123456789ABCDEFabcdef"
_LONGEST = 76

# Whether quoted-printable data can't have a byte as it is.
def _is_quoted(data: bytes, at: int, is_first: bool, quotetabs: bool, istext: bool, header: bool) -> bool:
    byte, is_last = data[at], at + 1 == len(data)
    if byte == 9 or byte == 32:
        return quotetabs or is_last
    if byte == 10 or byte == 13:
        return not istext
    if byte == 46 and is_first:
        return is_last or data[at + 1] in b"\r\n\0"
    return byte < 33 or byte > 126 or byte == 61 or header and byte == 95

def b2a_qp(data: bytes | bytearray, quotetabs: bool = False, istext: bool = True, header: bool = False) -> bytes:
    data = bytes(data)
    first = data.find(b"\n")
    end = b"\r\n" if first > 0 and data[first - 1] == 13 else b"\n"
    out = bytearray()
    at = width = 0
    while at < len(data):
        byte = data[at]
        if _is_quoted(data, at, width == 0, quotetabs, istext, header):
            if width + 3 >= _LONGEST:
                out += b"=" + end
                width = 0
            out += bytes([61, _HEX[byte >> 4], _HEX[byte & 15]])
            width += 3
        elif istext and (byte == 10 or byte == 13 and data[at + 1:at + 2] == b"\n"):
            if out and out[-1] in b" \t":
                # Nobody could see this at the end of a line.
                blank = out.pop()
                out += bytes([61, _HEX[blank >> 4], _HEX[blank & 15]])
            out += end
            width = 0
            at += byte == 13
        else:
            if at + 1 < len(data) and data[at + 1] != 10 and width + 1 >= _LONGEST:
                out += b"=" + end
                width = 0
            out.append(95 if header and byte == 32 else byte)
            width += 1
        at += 1
    return bytes(out)

def a2b_qp(data: bytes | bytearray | str, header: bool = False) -> bytes:
    data = _from_text(data)
    out = bytearray()
    at = 0
    while at < len(data):
        byte = data[at]
        at += 1
        if byte != 61:
            out.append(32 if header and byte == 95 else byte)
        elif at == len(data):
            break
        elif data[at] in b"\r\n":
            line_end = data.find(b"\n", at)
            at = len(data) if line_end < 0 else line_end + 1
        elif data[at] == 61:
            out.append(61)
            at += 1
        elif at + 1 < len(data) and data[at] in _DIGITS and data[at + 1] in _DIGITS:
            out.append(_digit(data[at]) << 4 | _digit(data[at + 1]))
            at += 2
        else:
            out.append(61)
    return bytes(out)
