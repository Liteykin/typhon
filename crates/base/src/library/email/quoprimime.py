# Quoted-printable for the headers and the bodies of messages. A text stands for bytes here, with
# one character for each.
_IN_HEADERS = "!*+-/0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
_HEX = "0123456789ABCDEFabcdef"

def _is_plain(number: int) -> bool:
    return 32 <= number <= 126 and number != 61 or number == 9

def header_check(octet: int) -> bool:
    return chr(octet) not in _IN_HEADERS

def body_check(octet: int) -> bool:
    return not _is_plain(octet)

def header_length(bytearray: bytes) -> int:
    return sum([1 if chr(number) in _IN_HEADERS or number == 32 else 3 for number in bytearray])

def body_length(bytearray: bytes) -> int:
    return sum([1 if _is_plain(number) else 3 for number in bytearray])

def quote(c: str) -> str:
    if ord(c) > 255:
        raise IndexError("list index out of range")
    return f"={ord(c):02X}"

def unquote(s: str) -> str:
    return chr(int(s[1:3], 16))

def header_encode(header_bytes: bytes, charset: str = "iso-8859-1") -> str:
    if not header_bytes:
        return ""
    parts = [
        "_" if number == 32 else chr(number) if chr(number) in _IN_HEADERS else f"={number:02X}"
        for number in header_bytes
    ]
    return f"=?{charset}?q?{"".join(parts)}?="

# One line with breaks in it, none of which is within an escape.
def _broken(line: str, size: int, eol: str) -> str:
    pieces: list[str] = []
    at = 0
    while len(line) - at > size:
        end = at + size - 1
        if line[end - 1] == "=":
            end -= 1
        elif line[end - 2] == "=":
            end -= 2
        pieces.append(line[at:end])
        at = end
    rest = line[at:]
    if rest[-1:] in (" ", "\t"):
        # A space at the end could get lost on the way.
        room = size - len(rest)
        if room >= 2:
            rest = rest[:-1] + quote(rest[-1])
        elif room == 1:
            pieces.append(rest)
            rest = ""
        else:
            pieces.append(rest[:-1])
            rest = quote(rest[-1])
    return f"={eol}".join([*pieces, rest])

def body_encode(body: str, maxlinelen: int = 76, eol: str = "\n") -> str:
    if maxlinelen < 4:
        raise ValueError("maxlinelen must be at least 4")
    if not body:
        return body
    quoted = "".join(
        [c if ord(c) > 255 or _is_plain(ord(c)) or c in "\r\n" else quote(c) for c in body]
    )
    lines = [_broken(line, maxlinelen, eol) for line in quoted.splitlines()]
    if quoted[-1] in "\r\n":
        lines.append("")
    return eol.join(lines)

def decode(encoded: str, eol: str = "\n") -> str:
    if not encoded:
        return encoded
    lines: list[str] = []
    is_open = False
    for line in encoded.splitlines():
        line = line.rstrip()
        parts = line.split("=")
        found = [parts[0]]
        at = len(parts[0])
        while at < len(line):
            code = line[at + 1:at + 3]
            if len(code) == 2 and code[0] in _HEX and code[1] in _HEX:
                found.append(chr(int(code, 16)))
                at += 3
            else:
                if at + 1 < len(line):
                    found.append("=")
                at += 1
            end = line.find("=", at)
            end = end if end >= 0 else len(line)
            found.append(line[at:end])
            at = end
        is_open = line[-1:] == "="
        lines.append("".join(found) + ("" if is_open else eol))
    text = "".join(lines)
    return text if is_open or encoded[-1] in "\r\n" else text.removesuffix(eol)

def body_decode(encoded: str, eol: str = "\n") -> str:
    return decode(encoded, eol)

def decodestring(encoded: str, eol: str = "\n") -> str:
    return decode(encoded, eol)

def header_decode(s: str) -> str:
    text = s.replace("_", " ")
    first, *parts = text.split("=")
    found = [first]
    for part in parts:
        is_code = len(part) > 1 and part[0] in _HEX and part[1] in _HEX
        found.append(chr(int(part[:2], 16)) + part[2:] if is_code else "=" + part)
    return "".join(found)
