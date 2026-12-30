# Later: HTMLParser.check_for_whole_start_tag HTMLParser.clear_cdata_mode HTMLParser.goahead HTMLParser.parse_bogus_comment HTMLParser.parse_comment HTMLParser.parse_declaration HTMLParser.parse_endtag HTMLParser.parse_html_declaration HTMLParser.parse_marked_section HTMLParser.parse_pi HTMLParser.parse_starttag HTMLParser.set_cdata_mode HTMLParser.updatepos
# Tells a class about each part of a web page.
from html import _end_of, _numbered, unescape
from html.entities import html5

_SPACES = "\t\n\r\f "
_LETTERS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
_DIGITS = "0123456789"

# The first place from which on one of these comes.
def _before(text: str, at: int, stops: str) -> int:
    while at < len(text) and text[at] not in stops:
        at += 1
    return at

def _is_letter(text: str, at: int) -> bool:
    return at < len(text) and text[at] in _LETTERS

# In attributes a name without ";" only counts if nothing follows that could belong to it.
def _attribute(text: str) -> str:
    parts: list[str] = []
    done, at = 0, text.find("&")
    while at >= 0:
        value, end = "", at + 1
        if text.startswith("#", at + 1):
            found = _numbered(text, at + 2)
            if found is not None:
                value, end = found
        elif _is_letter(text, at + 1):
            stop = _end_of(text, at + 1, _LETTERS + _DIGITS)
            if text.startswith(";", stop):
                stop += 1
            if not text.startswith("=", stop) or text[stop - 1] == ";":
                name = html5.get(text[at + 1:stop])
                if name is not None:
                    value, end = name, stop
        if end > at + 1:
            parts.append(text[done:at])
            parts.append(value)
            done = end
        at = text.find("&", end)
    return "".join(parts) + text[done:] if parts else text

class HTMLParser:
    CDATA_CONTENT_ELEMENTS = ("script", "style", "xmp", "iframe", "noembed", "noframes")
    RCDATA_CONTENT_ELEMENTS = ("textarea", "title")

    def __init__(self, *, convert_charrefs: bool = True, scripting: bool = False) -> None:
        self.convert_charrefs = convert_charrefs
        self.scripting = scripting
        self.rawdata = ""
        self.lasttag = "???"
        self.lineno = 1
        self.offset = 0
        self.cdata_elem: str | None = None
        self._has_names = True
        self._start_text: str | None = None
        self._waiting: list[str] = []
        self._missing = 1
        self.reset()

    def reset(self) -> None:
        self.rawdata = ""
        self.lasttag = "???"
        self.lineno = 1
        self.offset = 0
        self.cdata_elem = None
        self._has_names = True
        self._waiting = []
        self._missing = 1

    # If nothing could be handled, the text is only read again once it is twice as long. This way a
    # long part that comes in many small pieces takes no longer than any other text.
    def feed(self, data: str) -> None:
        self._waiting.append(data)
        self._missing -= len(data)
        if self._missing <= 0:
            self._read(False)

    def close(self) -> None:
        self._read(True)

    def getpos(self) -> tuple[int, int]:
        return self.lineno, self.offset

    def get_starttag_text(self) -> str | None:
        return self._start_text

    # ---- What a class can do with the parts ----

    def handle_startendtag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.handle_starttag(tag, attrs)
        self.handle_endtag(tag)

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None: pass
    def handle_endtag(self, tag: str) -> None: pass
    def handle_charref(self, name: str) -> None: pass
    def handle_entityref(self, name: str) -> None: pass
    def handle_data(self, data: str) -> None: pass
    def handle_comment(self, data: str) -> None: pass
    def handle_decl(self, decl: str) -> None: pass
    def handle_pi(self, data: str) -> None: pass
    def unknown_decl(self, data: str) -> None: pass

    # ---- One part after the other ----

    def _read(self, is_end: bool) -> None:
        text, at = self.rawdata + "".join(self._waiting), 0
        self.rawdata = text
        self._waiting = []
        while at < len(text):
            end = self._part(text, at, is_end)
            if end < 0:
                # The rest of it may still come.
                break
            self._move(text, at, end)
            at = end
        self.rawdata = text[at:]
        self._missing = max(len(self.rawdata), 1) if at == 0 else 1

    def _move(self, text: str, at: int, end: int) -> None:
        lines = text.count("\n", at, end)
        if lines:
            self.lineno += lines
            self.offset = end - text.rfind("\n", at, end) - 1
        else:
            self.offset += end - at

    # Handles what starts at a place. The answer is where it ends, or -1 if that isn't known yet.
    def _part(self, text: str, at: int, is_end: bool) -> int:
        if self.cdata_elem is not None:
            return self._raw(text, at, self.cdata_elem, is_end)
        if text[at] == "&" and not self.convert_charrefs:
            return self._reference(text, at, is_end)
        if text[at] != "<":
            return self._words(text, at, is_end)
        if _is_letter(text, at + 1):
            return self._start_tag(text, at, is_end)
        sign = text[at + 1:at + 2]
        if sign == "/":
            return self._end_tag(text, at, is_end)
        if sign == "!":
            return self._declaration(text, at, is_end)
        if sign == "?":
            end = text.find(">", at)
            if end < 0 and not is_end:
                return -1
            self.handle_pi(text[at + 2:end] if end >= 0 else text[at + 2:])
            return end + 1 if end >= 0 else len(text)
        if not sign and not is_end:
            return -1
        self.handle_data("<")
        return at + 1

    def _say(self, words: str) -> None:
        self.handle_data(unescape(words) if self.convert_charrefs and self._has_names else words)

    # Whether the end of the text could be a part of a reference.
    def _is_open(self, text: str, at: int) -> bool:
        start = text.rfind("&", max(at, len(text) - 34))
        return start >= 0 and _before(text, start, _SPACES + ";") == len(text)

    def _words(self, text: str, at: int, is_end: bool) -> int:
        end = text.find("<", at)
        if not self.convert_charrefs:
            reference = text.find("&", at, end if end >= 0 else len(text))
            end = reference if reference >= 0 else end
        elif end < 0 and not is_end and self._is_open(text, at):
            return -1
        end = end if end >= 0 else len(text)
        self._say(text[at:end])
        return end

    # The text of elements such as `script`, in which only their own end tag counts.
    def _raw(self, text: str, at: int, element: str, is_end: bool) -> int:
        if element == "plaintext":
            self.handle_data(text[at:])
            return len(text)
        end = at
        while True:
            end = text.find("</", end)
            if end < 0:
                break
            after = end + 2 + len(element)
            if text[end + 2:after].lower() == element and after < len(text) and text[after] in _SPACES + "/>":
                break
            end += 2
        if self._has_names and not self.convert_charrefs:
            reference = text.find("&", at, end if end >= 0 else len(text))
            if reference == at:
                return self._reference(text, at, is_end)
            end = reference if reference >= 0 else end
        if end < 0:
            if not is_end:
                return -1
            end = len(text)
        if end == at:
            return self._end_tag(text, at, is_end)
        self._say(text[at:end])
        return end

    def _reference(self, text: str, at: int, is_end: bool) -> int:
        start = at + 1
        if text.startswith("#", start):
            is_hex = text[at + 2:at + 3] in ("x", "X")
            first = at + 3 if is_hex else at + 2
            end = _end_of(text, first, _DIGITS + "abcdefABCDEF" if is_hex else _DIGITS)
            if end == first and len(text) > at + 3:
                self.handle_data("&#")
                return at + 2
            if end == first and is_end:
                self.handle_data(text[at:])
                return len(text)
            is_open = end == len(text) or text[end] in "abcdefABCDEF"
            if end == first or is_open and not is_end:
                return -1
            if is_open:
                end = len(text)
            self.handle_charref(text[at + 2:end])
        elif _is_letter(text, start):
            end = _end_of(text, start, _LETTERS + _DIGITS + "-.")
            if end == len(text):
                # More letters may follow, but the name up to the last of these signs is whole.
                sign = max(text.rfind("-", start), text.rfind(".", start))
                if sign < 0 and not is_end:
                    return -1
                end = sign if sign >= 0 else end
            self.handle_entityref(text[start:end])
        elif start == len(text) and not is_end:
            return -1
        else:
            self.handle_data("&")
            return start
        return end + 1 if text.startswith(";", end) else end

    # ---- Tags ----

    # The attributes of a tag, where it ends, and whether a "/" ends it that isn't part of a value.
    def _attributes(self, text: str, at: int) -> tuple[list[tuple[str, str | None]], int, bool]:
        found: list[tuple[str, str | None]] = []
        while True:
            start = at
            at = _end_of(text, at, _SPACES + "/")
            if at == len(text):
                return found, -1, False
            if text[at] == ">":
                return found, at, at > start and text[at - 1] == "/"
            # A name can start with any other sign, also with "=".
            end = _before(text, at + 1, _SPACES + "/>=")
            name = text[at:end].lower()
            at = _end_of(text, end, _SPACES)
            if not text.startswith("=", at):
                found.append((name, None))
                continue
            at = _end_of(text, at + 1, _SPACES)
            quote = text[at:at + 1]
            if quote in ("'", '"'):
                end = text.find(quote, at + 1)
                if end < 0:
                    return found, -1, False
                value, at = text[at + 1:end], end + 1
            else:
                end = _before(text, at, _SPACES + ">")
                value, at = text[at:end], end
            found.append((name, _attribute(value)))

    def _start_tag(self, text: str, at: int, is_end: bool) -> int:
        name_end = _before(text, at + 1, _SPACES + "/>")
        attributes, end, is_whole = self._attributes(text, name_end)
        if end < 0:
            return len(text) if is_end else -1
        tag = text[at + 1:name_end].lower()
        self.lasttag = tag
        self._start_text = text[at:end + 1]
        if is_whole:
            self.handle_startendtag(tag, attributes)
            return end + 1
        self.handle_starttag(tag, attributes)
        if tag in self.CDATA_CONTENT_ELEMENTS or tag == "plaintext" or self.scripting and tag == "noscript":
            self.cdata_elem = tag
            self._has_names = False
        elif tag in self.RCDATA_CONTENT_ELEMENTS:
            self.cdata_elem = tag
        return end + 1

    def _end_tag(self, text: str, at: int, is_end: bool) -> int:
        if at + 2 == len(text):
            if is_end:
                self.handle_data("</")
            return len(text) if is_end else -1
        if text[at + 2] == ">":
            return at + 3
        if not _is_letter(text, at + 2):
            return self._remark(text, at, is_end)
        name_end = _before(text, at + 2, _SPACES + "/>")
        _, end, _ = self._attributes(text, name_end)
        if end < 0:
            return len(text) if is_end else -1
        self.handle_endtag(text[at + 2:name_end].lower())
        self.cdata_elem = None
        self._has_names = True
        return end + 1

    # Something that looks like a tag but isn't one counts as a comment.
    def _remark(self, text: str, at: int, is_end: bool) -> int:
        end = text.find(">", at + 2)
        if end < 0 and not is_end:
            return -1
        self.handle_comment(text[at + 2:end] if end >= 0 else text[at + 2:])
        return end + 1 if end >= 0 else len(text)

    def _declaration(self, text: str, at: int, is_end: bool) -> int:
        if text.startswith("<!--", at):
            return self._comment(text, at + 4, is_end)
        if text.startswith("<![CDATA[", at):
            end = text.find("]]>", at + 9)
            if end < 0 and not is_end:
                return -1
            self.unknown_decl(text[at + 3:end] if end >= 0 else text[at + 3:])
            return end + 3 if end >= 0 else len(text)
        if text[at:at + 9].lower() != "<!doctype":
            return self._remark(text, at, is_end)
        end = text.find(">", at + 9)
        if end < 0 and not is_end:
            return -1
        self.handle_decl(text[at + 2:end] if end >= 0 else text[at + 2:])
        return end + 1 if end >= 0 else len(text)

    def _comment(self, text: str, at: int, is_end: bool) -> int:
        for short in (">", "->"):
            if text.startswith(short, at):
                self.handle_comment("")
                return at + len(short)
        end = text.find("--", at)
        while end >= 0:
            for close in ("-->", "--!>"):
                if text.startswith(close, end):
                    self.handle_comment(text[at:end])
                    return end + len(close)
            end = text.find("--", end + 1)
        if not is_end:
            return -1
        rest = text[at:]
        for part in ("--!", "--", "-"):
            if rest.endswith(part):
                rest = rest.removesuffix(part)
                break
        self.handle_comment(rest)
        return len(text)
