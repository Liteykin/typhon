# Text for web pages, and back.
from html.entities import html5

def escape(s: str, quote: bool = True) -> str:
    # The `&` comes first, because the others bring one along.
    s = s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    return s.replace('"', "&quot;").replace("'", "&#x27;") if quote else s

# What the numbers from 128 mean in pages that were written for Windows.
_WINDOWS = "€\x81‚ƒ„…†‡ˆ‰Š‹Œ\x8dŽ\x8f\x90‘’“”•–—˜™š›œ\x9džŸ"

def _by_number(number: int) -> str:
    if number == 0 or 0xD800 <= number <= 0xDFFF or number > 0x10FFFF:
        return "\ufffd"
    if 0x80 <= number <= 0x9F:
        return _WINDOWS[number - 0x80]
    if number < 32 and number not in (9, 10, 12, 13) or number == 127:
        return ""
    if 0xFDD0 <= number <= 0xFDEF or number & 0xFFFE == 0xFFFE:
        return ""
    return chr(number)

# The end of the digits or letters from a place on.
def _end_of(text: str, at: int, allowed: str) -> int:
    while at < len(text) and text[at] in allowed:
        at += 1
    return at

# The character for a number after "&#", and where the text goes on.
def _numbered(text: str, at: int) -> tuple[str, int] | None:
    is_hex = text[at:at + 1] in ("x", "X")
    start = at + 1 if is_hex else at
    end = _end_of(text, start, "0123456789abcdefABCDEF" if is_hex else "0123456789")
    if start == end:
        return None
    digits = text[start:end].lstrip("0")
    number = int(digits or "0", 16 if is_hex else 10) if len(digits) < 9 else 0x110000
    return _by_number(number), end + 1 if text.startswith(";", end) else end

# The character for a name after "&". The longest name that fits counts.
def _named(text: str, at: int) -> tuple[str, int] | None:
    end = at
    while end < len(text) and end < at + 32 and text[end] not in "\t\n\f <&#;":
        end += 1
    if text.startswith(";", end):
        end += 1
    for stop in range(end, at + 1, -1):
        found = html5.get(text[at:stop])
        if found is not None:
            return found, stop
    return None

def unescape(s: str) -> str:
    parts: list[str] = []
    done, at = 0, s.find("&")
    while at >= 0:
        found = _numbered(s, at + 2) if s.startswith("#", at + 1) else _named(s, at + 1)
        if found is None:
            at = s.find("&", at + 1)
            continue
        parts.append(s[done:at])
        parts.append(found[0])
        done = found[1]
        at = s.find("&", done)
    return "".join(parts) + s[done:] if parts else s
