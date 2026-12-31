# Base16, Base32, Base64, Base85 and Ascii85.
import binascii
from binascii import Error, _base64, _from_text
from io import BufferedIOBase
from warnings import _deprecated_here, _warned_here

MAXLINESIZE = 76
MAXBINSIZE = 57
bytes_types: tuple[type[bytes], type[bytearray]] = (bytes, bytearray)

def _with(altchars: bytes) -> bytes:
    if len(altchars) != 2:
        raise ValueError(f"invalid altchars: {altchars!r}")
    return binascii.BASE64_ALPHABET[:62] + altchars

def b64encode(s: bytes | bytearray, altchars: bytes | None = None, *, padded: bool = True, wrapcol: int = 0) -> bytes:
    alphabet = binascii.BASE64_ALPHABET if altchars is None else _with(altchars)
    return _base64(s, padded, wrapcol, alphabet)

def standard_b64encode(s: bytes | bytearray) -> bytes:
    return b64encode(s)

def urlsafe_b64encode(s: bytes | bytearray, *, padded: bool = True) -> bytes:
    return _base64(s, padded, 0, binascii.URLSAFE_BASE64_ALPHABET)

# The first `+` or `/` that isn't in the alphabet. Python reads it all the same, and says that this ends some day.
def _unexpected(data: bytes, altchars: bytes) -> int:
    for byte in b"+/":
        if byte not in altchars and byte in data:
            return byte
    return -1

def b64decode(s: bytes | bytearray | str, altchars: bytes | str | None = None, validate: bool | None = None, *,
              padded: bool = True, ignorechars: bytes | None = None, canonical: bool = False,
              _place: str = __place__) -> bytes:
    data = _from_text(s)
    strict = ignorechars is not None if validate is None else validate
    if altchars is None:
        return binascii.a2b_base64(data, strict_mode=strict, padded=padded, ignorechars=ignorechars,
                                   canonical=canonical)
    others = _from_text(altchars)
    alphabet = _with(others)
    if ignorechars is not None:
        return binascii.a2b_base64(data, strict_mode=strict, alphabet=alphabet, padded=padded, ignorechars=ignorechars,
                                   canonical=canonical)
    unexpected = _unexpected(data, others)
    data = data.translate(bytes.maketrans(others, b"+/"))
    result = binascii.a2b_base64(data, strict_mode=strict, padded=padded, canonical=canonical)
    if unexpected >= 0:
        start = f"invalid character {chr(unexpected)!a} in Base64 data with altchars={others!r} and "
        if strict:
            _deprecated_here(start + "validate=True will be an error in future Python versions", _place)
        else:
            _warned_here(FutureWarning(start + "validate=False will be discarded in future Python versions"), _place)
    return result

def standard_b64decode(s: bytes | bytearray | str) -> bytes:
    return binascii.a2b_base64(_from_text(s), strict_mode=False)

def urlsafe_b64decode(s: bytes | bytearray | str, *, padded: bool = False,
                      _place: str = __place__) -> bytes:
    data = _from_text(s)
    unexpected = _unexpected(data, b"-_")
    result = binascii.a2b_base64(data.translate(bytes.maketrans(b"-_", b"+/")), strict_mode=False, padded=padded)
    if unexpected >= 0:
        text = (f"invalid character {chr(unexpected)!a} in URL-safe Base64 data will be discarded in future "
                "Python versions")
        _warned_here(FutureWarning(text), _place)
    return result

def encodebytes(s: bytes | bytearray) -> bytes:
    return binascii.b2a_base64(s, wrapcol=MAXLINESIZE) if s else b""

def decodebytes(s: bytes | bytearray) -> bytes:
    return binascii.a2b_base64(bytes(s))

def b32encode(s: bytes | bytearray, *, padded: bool = True, wrapcol: int = 0) -> bytes:
    return binascii.b2a_base32(s, padded=padded, wrapcol=wrapcol)

def b32decode(s: bytes | bytearray | str, casefold: bool = False, map01: bytes | str | None = None, *,
              padded: bool = True, ignorechars: bytes = b"", canonical: bool = False) -> bytes:
    data = _from_text(s)
    if map01 is not None:
        data = data.translate(bytes.maketrans(b"01", b"O" + _from_text(map01)))
    return binascii.a2b_base32(data.upper() if casefold else data, padded=padded, ignorechars=ignorechars,
                               canonical=canonical)

def b32hexencode(s: bytes | bytearray, *, padded: bool = True, wrapcol: int = 0) -> bytes:
    return binascii.b2a_base32(s, padded=padded, wrapcol=wrapcol, alphabet=binascii.BASE32HEX_ALPHABET)

def b32hexdecode(s: bytes | bytearray | str, casefold: bool = False, *, padded: bool = True, ignorechars: bytes = b"",
                 canonical: bool = False) -> bytes:
    data = _from_text(s)
    return binascii.a2b_base32(data.upper() if casefold else data, alphabet=binascii.BASE32HEX_ALPHABET, padded=padded,
                               ignorechars=ignorechars, canonical=canonical)

def b16encode(s: bytes | bytearray, *, wrapcol: int = 0) -> bytes:
    if wrapcol < 0:
        raise ValueError("Negative wrapcol")
    text = binascii.hexlify(s).upper()
    return binascii._in_lines(text, wrapcol, 2)

def b16decode(s: bytes | bytearray | str, casefold: bool = False, *, ignorechars: bytes = b"") -> bytes:
    data = _from_text(s)
    if not casefold:
        for byte in b"abcdef":
            if byte in data and byte not in ignorechars:
                raise Error("Non-base16 digit found")
        data = data.translate(None, delete=b"abcdef")
    return binascii.unhexlify(data, ignorechars=ignorechars)

def a85encode(b: bytes | bytearray, *, foldspaces: bool = False, wrapcol: int = 0, pad: bool = False,
              adobe: bool = False) -> bytes:
    return binascii.b2a_ascii85(b, foldspaces=foldspaces, wrapcol=wrapcol, pad=pad, adobe=adobe)

def a85decode(b: bytes | bytearray | str, *, foldspaces: bool = False, adobe: bool = False,
              ignorechars: bytes = b" \t\n\r\v", canonical: bool = False) -> bytes:
    return binascii.a2b_ascii85(b, foldspaces=foldspaces, adobe=adobe, ignorechars=ignorechars, canonical=canonical)

def b85encode(b: bytes | bytearray, pad: bool = False, *, wrapcol: int = 0) -> bytes:
    return binascii.b2a_base85(b, pad=pad, wrapcol=wrapcol)

def b85decode(b: bytes | bytearray | str, *, ignorechars: bytes = b"", canonical: bool = False) -> bytes:
    return binascii.a2b_base85(b, ignorechars=ignorechars, canonical=canonical)

def z85encode(s: bytes | bytearray, pad: bool = False, *, wrapcol: int = 0) -> bytes:
    return binascii.b2a_base85(s, pad=pad, wrapcol=wrapcol, alphabet=binascii.Z85_ALPHABET)

def z85decode(s: bytes | bytearray | str, *, ignorechars: bytes = b"", canonical: bool = False) -> bytes:
    return binascii.a2b_base85(s, alphabet=binascii.Z85_ALPHABET, ignorechars=ignorechars, canonical=canonical)

def encode(input: BufferedIOBase, output: BufferedIOBase) -> None:
    while s := input.read(MAXBINSIZE):
        while len(s) < MAXBINSIZE and (more := input.read(MAXBINSIZE - len(s))):
            s += more
        output.write(binascii.b2a_base64(s))

def decode(input: BufferedIOBase, output: BufferedIOBase) -> None:
    while line := input.readline():
        output.write(binascii.a2b_base64(line))
