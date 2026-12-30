# Base64 for the headers and the bodies of messages.
from binascii import a2b_base64, b2a_base64

def header_length(bytearray: bytes) -> int:
    return (len(bytearray) + 2) // 3 * 4

def header_encode(header_bytes: str | bytes, charset: str = "iso-8859-1") -> str:
    if not header_bytes:
        return ""
    data = header_bytes.encode(charset) if isinstance(header_bytes, str) else header_bytes
    return f"=?{charset}?b?{b2a_base64(data, newline=False).decode("ascii")}?="

def body_encode(s: bytes, maxlinelen: int = 76, eol: str = "\n") -> str:
    size = maxlinelen * 3 // 4 or len(s)
    return "".join([b2a_base64(s[at:at + size], newline=False).decode("ascii") + eol for at in range(0, len(s), size)])

def decode(string: str | bytes) -> bytes:
    if not string:
        return b""
    return a2b_base64(string.encode("raw-unicode-escape") if isinstance(string, str) else string)

def body_decode(string: str | bytes) -> bytes:
    return decode(string)

def decodestring(string: str | bytes) -> bytes:
    return decode(string)
