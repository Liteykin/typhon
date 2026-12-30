# Later: a85decode a85encode b32hexdecode b32hexencode b85decode b85encode decode encode z85decode z85encode b16decode(ignorechars) b16encode(wrapcol) b32decode(canonical) b32decode(ignorechars) b32decode(padded) b32encode(wrapcol) b64decode(canonical) b64decode(ignorechars) b64encode(wrapcol)
from binascii import Error, _BASE64, _from_text, _in_base64, _of_base64, _places, hexlify, unhexlify

def RefuseLater(allowed: bool, text: str) -> None: ...

_URL_SAFE = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
_BASE32 = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"

def _with(altchars: bytes) -> bytes:
    if len(altchars) != 2:
        raise ValueError(f"invalid altchars: {altchars!r}")
    return _BASE64[:62] + altchars

def b64encode(s: bytes | bytearray, altchars: bytes | None = None, *, padded: bool = True) -> bytes:
    return bytes(_in_base64(s, _BASE64 if altchars is None else _with(altchars), padded))

def standard_b64encode(s: bytes | bytearray) -> bytes:
    return bytes(_in_base64(s, _BASE64, True))

def urlsafe_b64encode(s: bytes | bytearray, *, padded: bool = True) -> bytes:
    return bytes(_in_base64(s, _URL_SAFE, padded))

def b64decode(s: bytes | bytearray | str, altchars: bytes | None = None, validate: bool = False,
              *, padded: bool = True) -> bytes:
    data = _from_text(s)
    if altchars is None:
        return _of_base64(data, _BASE64, validate, padded)
    for byte in b"+/":
        RefuseLater(byte in altchars or byte not in data, "`+` and `/` beside `altchars` is not supported yet")
    return _of_base64(data, _with(altchars), validate, padded)

def standard_b64decode(s: bytes | bytearray | str) -> bytes:
    return _of_base64(_from_text(s), _BASE64, False, True)

def urlsafe_b64decode(s: bytes | bytearray | str, *, padded: bool = False) -> bytes:
    data = _from_text(s)
    for byte in b"+/":
        RefuseLater(byte not in data, "`+` and `/` in URL-safe Base64 data is not supported yet")
    return _of_base64(data, _URL_SAFE, False, padded)

def encodebytes(s: bytes | bytearray) -> bytes:
    result = bytearray()
    for start in range(0, len(s), 57):
        result += _in_base64(s[start:start + 57], _BASE64, True)
        result.append(10)
    return bytes(result)

def decodebytes(s: bytes | bytearray) -> bytes:
    return _of_base64(bytes(s), _BASE64, False, True)

def b32encode(s: bytes | bytearray, *, padded: bool = True) -> bytes:
    result = bytearray()
    bits, count = 0, 0
    for byte in bytes(s):
        bits = (bits << 8 | byte) & 0xFFFF
        count += 8
        while count >= 5:
            count -= 5
            result.append(_BASE32[bits >> count & 31])
    if count > 0:
        result.append(_BASE32[bits << 5 - count & 31])
    while padded and len(result) % 8 > 0:
        result.append(61)
    return bytes(result)

def b32decode(s: bytes | bytearray | str, casefold: bool = False, map01: bytes | str | None = None) -> bytes:
    data = _from_text(s)
    if map01 is not None:
        data = data.replace(b"0", b"O").replace(b"1", _from_text(map01))
    if casefold:
        data = data.upper()
    places = _places(_BASE32)
    result = bytearray()
    bits, count, ends = 0, 0, 0
    total = 0
    for byte in data:
        if byte == 61:
            ends += 1
            if count == 0:
                raise Error("Excess padding not allowed" if total > 0 else "Leading padding not allowed")
            if count in (1, 3, 6):
                break
            if count + ends > 8:
                raise Error("Excess padding not allowed")
            continue
        place = places[byte]
        if place == 255:
            raise Error("Only base32 data is allowed")
        if ends > 0:
            raise Error("Excess data after padding" if count + ends == 8 else "Discontinuous padding not allowed")
        ends = 0
        total += 1
        bits = (bits << 5 | place) & 0xFFFF
        count += 1
        # How many bits there are beyond the last whole byte.
        beyond = count * 5 % 8
        if beyond < 5:
            result.append(bits >> beyond & 255)
        count %= 8
    if count in (1, 3, 6):
        raise Error(f"Invalid base32-encoded string: number of data characters ({total}) "
                    "cannot be 1, 3, or 6 more than a multiple of 8")
    if count > 0 and count + ends < 8:
        raise Error("Incorrect padding")
    return bytes(result)

def b16encode(s: bytes | bytearray) -> bytes:
    return hexlify(s).upper()

def b16decode(s: bytes | bytearray | str, casefold: bool = False) -> bytes:
    data = _from_text(s)
    if not casefold:
        for byte in b"abcdef":
            if byte in data:
                raise Error("Non-base16 digit found")
    return unhexlify(data)
