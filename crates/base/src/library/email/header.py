# Headers with other characters than ASCII, and how long ones are folded.
from builtins.functions import _Iterator
from binascii import Error
from collections.abc import Iterable, Iterator
from email.base64mime import decode as _base64_decode
from email.charset import Charset, UNKNOWN8BIT, _encoded, _from_raw, _with_raw
from email.errors import HeaderParseError
from email.quoprimime import header_decode as _quoted_decode

_US_ASCII = Charset("us-ascii")
_UTF8 = Charset("utf-8")

# The next encoded word: where it starts and ends, its character set, its coding, and its text.
def _next_word(line: str, at: int) -> tuple[int, int, str, str, str] | None:
    while (start := line.find("=?", at)) >= 0:
        charset, _, rest = line[start + 2:].partition("?")
        if rest[:1] in ("q", "Q", "b", "B") and rest[1:2] == "?" and "?=" in rest[2:]:
            text = rest[2:].partition("?=")[0]
            return start, start + len(charset) + len(text) + 7, charset.lower(), rest[0].lower(), text
        at = start + 1
    return None

def _decoded_word(coding: str, text: str) -> bytes:
    if coding == "q":
        return _quoted_decode(text).encode("raw-unicode-escape")
    try:
        return _base64_decode(text + "=" * (-len(text) % 4))
    except Error:
        raise HeaderParseError("Base64 decoding error")

def decode_header(header: str | Header) -> list[tuple[str | bytes, str | None]]:
    if isinstance(header, Header):
        return [(_encoded(text, str(charset)), str(charset)) for text, charset in header._chunks]
    if _next_word(header, 0) is None:
        return [(header, None)]
    # Texts without a character set, and words with one.
    words: list[tuple[bytes, str | None]] = []
    for line in header.splitlines():
        at = 0
        while (word := _next_word(line, at)) is not None:
            start, end, named, coding, text = word
            between = line[at:start] if at else line[:start].lstrip()
            if between and not (between.isspace() and words and words[-1][1] is not None):
                words.append((between.encode("raw-unicode-escape"), None))
            words.append((_decoded_word(coding, text), named))
            at = end
        rest = line[at:] if at else line.lstrip()
        if rest:
            words.append((rest.encode("raw-unicode-escape"), None))
    found: list[tuple[str | bytes, str | None]] = []
    last, name = words[0]
    for data, charset in words[1:]:
        if charset != name:
            found.append((last, name))
            last, name = data, charset
        else:
            last += data if name is not None else b" " + data
    found.append((last, name))
    return found

def make_header(
    decoded_seq: Iterable[tuple[str | bytes, str | None]], maxlinelen: int | None = None,
    header_name: str | None = None, continuation_ws: str = " ",
) -> Header:
    header = Header(maxlinelen=maxlinelen, header_name=header_name, continuation_ws=continuation_ws)
    for text, charset in decoded_seq:
        header.append(text, charset)
    return header

def _is_space(c: str) -> bool:
    return c.isspace() or c in ("(", ")", "\\")

class Header:
    __module__ = "email.header"

    def __init__(
        self, s: str | bytes | None = None, charset: str | Charset | None = None, maxlinelen: int | None = None,
        header_name: str | None = None, continuation_ws: str = " ", errors: str = "strict",
    ) -> None:
        self._charset = _US_ASCII if charset is None else Charset(charset) if isinstance(charset, str) else charset
        self._continuation_ws = continuation_ws
        self._chunks: list[tuple[str, Charset]] = []
        if s is not None:
            self.append(s, self._charset, errors)
        self._maxlinelen = 78 if maxlinelen is None else maxlinelen
        self._headerlen = 0 if header_name is None else len(header_name) + 2

    def __str__(self) -> str:
        parts: list[str] = []
        was_encoded = ends_in_space = False
        for text, charset in self._chunks:
            is_encoded = charset != "us-ascii"
            if charset == UNKNOWN8BIT:
                text = _from_raw(text).decode("ascii", "replace")
            if parts:
                starts_in_space = text != "" and _is_space(text[0])
                if was_encoded and not is_encoded and not starts_in_space:
                    parts.append(" ")
                elif not was_encoded and is_encoded and not ends_in_space:
                    parts.append(" ")
            ends_in_space = text != "" and _is_space(text[-1])
            was_encoded = is_encoded
            parts.append(text)
        return "".join(parts)

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Header):
            return str(self) == str(other)
        return isinstance(other, str) and other == str(self)

    def append(self, s: str | bytes, charset: str | Charset | None = None, errors: str = "strict") -> None:
        kind = self._charset if charset is None else Charset(charset) if isinstance(charset, str) else charset
        if isinstance(s, str):
            text = s
        else:
            codec = kind.input_codec or "us-ascii"
            text = _with_raw(s) if codec == UNKNOWN8BIT else s.decode(codec, errors)
        codec = kind.output_codec or "us-ascii"
        if codec == "us-ascii" and not text.isascii() and errors == "strict":
            kind = _UTF8
            text.encode("utf-8")
        elif codec != UNKNOWN8BIT:
            text.encode(codec, errors)
        self._chunks.append((text, kind))

    # Joins neighbours with the same character set.
    def _join(self) -> None:
        chunks: list[tuple[str, Charset]] = []
        for text, charset in self._chunks:
            if chunks and chunks[-1][1] == charset:
                chunks[-1] = (f"{chunks[-1][0]} {text}", chunks[-1][1])
            else:
                chunks.append((text, charset))
        self._chunks = chunks

    def encode(self, splitchars: str = ";, \t", maxlinelen: int | None = None, linesep: str = "\n") -> str:
        self._join()
        size = self._maxlinelen if maxlinelen is None else maxlinelen
        folder = _Folder(self._headerlen, size or 1000000, self._continuation_ws, splitchars)
        was_encoded = ends_in_space = False
        for number, (text, charset) in enumerate(self._chunks):
            is_encoded = charset != "us-ascii"
            starts_in_space = text != "" and _is_space(text[0])
            if number and (not starts_in_space or is_encoded if was_encoded else is_encoded and not ends_in_space):
                folder.add(" ", "")
            ends_in_space = text != "" and _is_space(text[-1])
            was_encoded = is_encoded
            lines = text.splitlines() or [""]
            folder.feed("", lines[0], charset)
            for line in lines[1:]:
                folder.end_line()
                rest = line.lstrip()
                if charset.header_encoding is None:
                    folder.feed(line[:len(line) - len(rest)], rest, charset)
                else:
                    folder.feed(self._continuation_ws, " " + rest, charset)
            if len(lines) > 1:
                folder.end_line()
        if self._chunks:
            folder.add(" ", "")
        value = folder.text(linesep)
        lines = value.split("\n")
        for number, line in enumerate(lines[1:]):
            name, colon, _ = line.partition(":")
            if colon and " " not in name and "\t" not in name and (name or number and not lines[number]):
                raise HeaderParseError(f"header value appears to contain an embedded header: {value!r}")
        return value

# Puts words with the spaces before them into lines that aren't too long.
class _Folder:
    def __init__(self, taken: int, size: int, between: str, breaks: str) -> None:
        self._room = size
        self._between = between
        self._breaks = breaks
        self._lines: list[str] = []
        # What the name of the header takes in the first line, and the words of the line so far.
        self._before = taken
        self._parts: list[tuple[str, str]] = []

    def _width(self) -> int:
        return self._before + sum([len(space) + len(word) for space, word in self._parts])

    def _shown_parts(self) -> str:
        return "".join([space + word for space, word in self._parts])

    def add(self, space: str, word: str) -> None:
        self._parts.append((space, word))

    def end_line(self) -> None:
        if self._parts and self._parts[-1] == (" ", ""):
            self._parts.pop()
        if self._width():
            line = self._shown_parts()
            if not self._before and self._lines and (line == "" or line.isspace()):
                self._lines[-1] += line
            else:
                self._lines.append(line)
        self._parts = []
        self._before = 0

    def text(self, linesep: str) -> str:
        self.end_line()
        return linesep.join(self._lines)

    def _rooms(self) -> Iterator[int]:
        yield self._room - self._width()
        while True:
            yield self._room - len(self._between)

    def feed(self, space: str, text: str, charset: Charset) -> None:
        if charset.header_encoding is None:
            return self._feed_words(space + text)
        rooms: _Iterator[int] = self._rooms()
        first, *others = charset.header_encode_lines(text, rooms)
        if first is not None:
            self._add_folded(space, first)
        if others:
            self.end_line()
            last = others.pop()
            self._lines.extend([self._between + (line or "") for line in others])
            self.add(self._between, last or "")

    # Words with the spaces, tabs and line feeds before them.
    def _feed_words(self, text: str) -> None:
        at = 0
        while at < len(text):
            start = at
            while at < len(text) and text[at] in " \t":
                at += 1
            word = at
            while at < len(text) and text[at] not in " \t":
                at += 1
            self._add_folded(text[start:word], text[word:at])

    # Where the line can end so that `c` is at the end of it, or at the start of the next one.
    def _place_for(self, c: str) -> int:
        for at in range(len(self._parts) - 1, 0, -1):
            if c.isspace() and self._parts[at][0][:1] == c or self._parts[at - 1][1][-1:] == c:
                return at
        return 0

    def _add_folded(self, space: str, word: str) -> None:
        self.add(space, word)
        if self._width() <= self._room:
            return
        for c in self._breaks:
            if at := self._place_for(c):
                rest = self._parts[at:]
                self._parts = self._parts[:at]
                self._lines.append(self._shown_parts())
                self._parts = rest
                self._before = 0
                return
        # There is no good place in the line, so the word goes to the next one if the name of the
        # header isn't alone here.
        self._parts.pop()
        if self._before:
            self.end_line()
        self.add(space or " ", word)
