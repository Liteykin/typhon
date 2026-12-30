# Headers that know what is in them: addresses, dates, parameters and free text, and how they are
# folded into lines. What is unusual but could still be read stops the program.
import datetime
from binascii import Error as _Base64Error, a2b_base64, b2a_base64
from builtins.based import _str
from builtins.mail import Policy
from collections.abc import Iterable
from email.charset import _from_raw, _has_raw, _raw_number, _with_raw
from email.errors import HeaderMissingRequiredValue, HeaderParseError, HeaderWriteError, InvalidDateDefect
from email.errors import InvalidHeaderDefect, MessageDefect, ObsoleteHeaderDefect, UndecodableBytesDefect
from email.quoprimime import header_decode as _quoted_decode
from email.utils import format_datetime, parsedate_to_datetime
from typing import Any
from urllib.parse import quote as _percent, unquote_to_bytes as _from_percent

def RefuseLater(allowed: bool, text: str) -> None: ...

_SPACES = " \t"
_SPECIALS = "()<>@,:;.\"[]\\"
_IN_WORDS = "-!*+/0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
_NOT_IN_TOKENS = "()<>@,:;\\\"/[]?= \t"
_HEX = "0123456789ABCDEFabcdef"

def _in_quotes(text: str) -> str:
    return f'"{text.replace("\\", "\\\\").replace('"', '\\"')}"'

def _is_all_space(text: str) -> bool:
    return not text.strip(_SPACES)

def _odd(text: str, what: str) -> HeaderParseError:
    return HeaderParseError(f"expected {what} but found '{text}'")

# A part of a header. It is either text or made of other parts.
class _Piece:
    def __init__(
        self, kind: str, text: str, parts: list[_Piece] | None = None, breaks: bool = True, opens: bool = True,
    ) -> None:
        self.kind = kind
        self.text = text
        self.parts = parts
        # Whether it may go to a line of its own, and whether it can be an encoded word.
        self.breaks = breaks
        self.opens = opens
        self.params: list[tuple[str, str]] = []
        # Whether there are encoded words in a part of an address.
        self.has_words = kind == "vtext" or parts is not None and any(
            [part.has_words for part in parts]
        )

def _joined(kind: str, parts: list[_Piece], opens: bool = True) -> _Piece:
    return _Piece(kind, "".join([part.text for part in parts]), parts, True, opens)

def _space(text: str) -> _Piece:
    return _Piece("cfws", text, [_Piece("fws", text)])

# The text of an encoded word at the start of `value`, and what comes after it.
def _next_word(value: str) -> tuple[str, str] | None:
    end = value.find("?=", 2)
    if end < 0:
        return None
    inner = value[2:end]
    rest = value[end + 2:]
    if len(rest) > 1 and rest[0] in _HEX and rest[1] in _HEX and inner.count("?") < 2:
        # The text of the word starts with an escape.
        more, _, rest = rest.partition("?=")
        inner = f"{inner}?={more}"
    parts = inner.split("?")
    if len(parts) != 3 or parts[1] not in ("q", "Q", "b", "B"):
        return None
    charset = parts[0].partition("*")[0]
    data = _from_raw(parts[2]) if _has_raw(parts[2]) else parts[2].encode("ascii", "replace")
    if parts[1] in "qQ":
        data = _quoted_decode(_with_raw(data)).encode("latin-1") if data.isascii() else data
    else:
        data = _from_base64(data)
    return _decoded(data, charset), rest

def _from_base64(data: bytes) -> bytes:
    try:
        return a2b_base64(data + b"=" * (-len(data) % 4))
    except _Base64Error:
        return data

# Bytes that aren't right stay as they are.
def _decoded(data: bytes, charset: str) -> str:
    try:
        return _decoded_or_raw(data, charset)
    except LookupError:
        return _with_raw(data)

def _decoded_or_raw(data: bytes, charset: str) -> str:
    parts: list[str] = []
    while data:
        try:
            parts.append(data.decode(charset))
            break
        except UnicodeDecodeError as error:
            start, end = error.start, error.end
        parts.append(data[:start].decode(charset))
        parts.append(_with_raw(data[start:end]))
        data = data[end:]
    return "".join(parts)

# Words and the spaces between them.
def _words(text: str, kind: str) -> list[_Piece]:
    pieces: list[_Piece] = []
    at = 0
    while at < len(text):
        start = at
        is_space = text[at] in _SPACES
        while at < len(text) and (text[at] in _SPACES) == is_space:
            at += 1
        pieces.append(_Piece("fws" if is_space else kind, text[start:at]))
    return pieces

def _has_word(text: str) -> bool:
    start = text.find("=?")
    while start >= 0:
        parts = text[start + 2:].split("?", 2)
        if len(parts) == 3 and parts[1] in ("q", "Q", "b", "B") and "?=" in parts[2]:
            return True
        start = text.find("=?", start + 1)
    return False

# Free text, in which there can be encoded words. The spaces between two of them don't count.
def _free_text(value: str) -> _Piece:
    pieces: list[_Piece] = []
    while value:
        if value[0] in _SPACES:
            rest = value.lstrip(_SPACES)
            pieces.append(_Piece("fws", value[:len(value) - len(rest)]))
            value = rest
            continue
        is_plain = False
        if value.startswith("=?"):
            word = _next_word(value)
            if word is not None:
                text, value = word
                if len(pieces) > 1 and pieces[-1].kind == "fws" and pieces[-2].kind == "encoded-word":
                    pieces[-1] = _Piece("fws", "")
                pieces.append(_joined("encoded-word", _words(text, "utext")))
                continue
            is_plain = "?=" in value[2:]
        end = 0
        while end < len(value) and value[end] not in _SPACES:
            end += 1
        if not is_plain and _has_word(value[:end]):
            end = value.find("=?")
        pieces.append(_Piece("utext", value[:end]))
        value = value[end:]
    return _joined("unstructured", pieces)

# A character for bytes that nothing explains, unless all of them together are a text in UTF-8.
def _readable(text: str) -> str:
    if not _has_raw(text):
        return text
    parts: list[bytes] = []
    for c in text:
        number = _raw_number(c)
        parts.append(c.encode() if number < 0 else bytes([number]))
    return b"".join(parts).decode("utf-8", "replace")

def _encoded_word(text: str, charset: str) -> str:
    data = _from_raw(text) if charset == "unknown-8bit" else text.encode(charset)
    quoted = "".join(["_" if n == 32 else chr(n) if chr(n) in _IN_WORDS else f"={n:02X}" for n in data])
    if len(quoted) - (len(data) + 2) // 3 * 4 < 5:
        return f"=?{charset}?q?{quoted}?="
    return f"=?{charset}?b?{b2a_base64(data, newline=False).decode("ascii")}?="

# Puts the pieces of a header into lines that aren't too long.
class _Folder:
    def __init__(self, size: int | None, is_utf8: bool) -> None:
        self._size = size or 1000000000
        self._is_utf8 = is_utf8
        self.lines = [""]
        # Where the last encoded word starts, if it is at the end of the last line, and its
        # character set. Another word can join it.
        self._word = -1
        self._charset = ""
        self._was_word = False
        # Spaces at the start of the last line that get lost if a word follows there.
        self._lead = ""

    def _room(self) -> int:
        return self._size - len(self.lines[-1])

    # Takes a space from the end of the last line, which the next line can start with.
    def _last_space(self) -> str:
        last = self.lines[-1]
        if last[-1:] not in (" ", "\t"):
            return ""
        self.lines[-1] = last[:-1]
        return last[-1]

    def _add(self, text: str) -> None:
        self.lines[-1] += text
        if not _is_all_space(text):
            self._was_word = False
            self._lead = ""

    # The character set that a text needs, or nothing if it can stay as it is.
    def _needs(self, text: str) -> str:
        return "unknown-8bit" if _has_raw(text) else "" if self._is_utf8 or text.isascii() else "utf-8"

    # Tries to put a piece with encoded words into one line.
    def _add_whole(self, piece: _Piece) -> bool:
        inner = _Folder(self._size, self._is_utf8)
        inner.fold([piece] if piece.parts is None else piece.parts)
        if len(inner.lines) != 1:
            return False
        if len(inner.lines[0]) > self._room():
            self.lines.append(self._last_space())
        self.lines[-1] += inner.lines[0]
        self._was_word = False
        return True

    def fold(self, pieces: list[_Piece]) -> None:
        # The last one is the next one. An empty kind ends a piece without encoded words.
        waiting = pieces[::-1]
        closed = 0
        wants_word = False
        while waiting:
            piece = waiting.pop()
            if piece.kind == "":
                closed -= 1
                continue
            text = piece.text
            parts = piece.parts
            if piece.kind == "parameters":
                self._add_parameters(piece)
                continue
            if not self._is_utf8 and not text.isascii() and piece.kind in ("local-part", "domain"):
                shown = text.strip(_SPACES)
                problem = f"Non-ASCII {piece.kind} '{shown}' is invalid under current policy setting (utf8=False)"
                raise HeaderWriteError(problem)
            charset = self._needs(text)
            if charset or "\n" in text or "\r" in text:
                wants_word = True
            elif piece.kind in ("ptext", "vtext") or piece.has_words:
                wants_word = wants_word or any([c in _SPECIALS for c in text])
            if wants_word and closed == 0:
                if not piece.opens or parts is not None and any([not part.opens for part in parts]):
                    wants_word = False
                    self._word = -1
                    if piece.breaks and self._add_whole(piece):
                        continue
                if parts is not None:
                    waiting.extend(parts[::-1])
                    wants_word = False
                    continue
                if piece.opens:
                    self._add_word(text, charset or ("utf-8" if self._is_utf8 else "us-ascii"))
                    wants_word = False
                    continue
            if len(text) <= self._room():
                self._add(text)
                continue
            if piece.breaks and len(text) < self._size:
                space = self._last_space()
                if space or text[:1] in (" ", "\t"):
                    self.lines.append(space + text)
                    self._word = -1
                    self._lead = text if self._was_word and _is_all_space(text) else ""
                    self._was_word = False
                    continue
            if parts is not None:
                if piece.kind == "bare-quoted-string":
                    texts = ['"', *[_in_quotes(part.text)[1:-1] for part in parts], '"']
                    parts = [_Piece("quoted", part, None, True, False) for part in texts]
                if not piece.opens:
                    closed += 1
                    waiting.append(_Piece("", ""))
                waiting.extend(parts[::-1])
                continue
            if piece.opens and closed == 0:
                waiting.append(piece)
                wants_word = True
                continue
            space = "" if self.lines[-1].isspace() else self._last_space()
            if space or text[:1] in (" ", "\t"):
                self.lines.append(space + text)
                self._was_word = False
            else:
                self._add(text)

    def _add_word(self, text: str, charset: str) -> None:
        before = self._charset
        if self._word >= 0 and charset != before:
            if before == "unknown-8bit" or before == "utf-8" and charset != "us-ascii":
                self._word = -1
        self._charset = charset
        self._was_word = True
        if self._lead:
            text = self._lead + text
            self._lead = ""
            self.lines[-1] = " "
        elif self._word >= 0:
            last = self.lines[-1]
            text = _free_text(last[self._word:] + text).text
            self.lines[-1] = last[:self._word]
        elif text[0] in _SPACES:
            if self._room() == 0:
                self.lines.append(self._last_space())
            self.lines[-1] += text[0]
            text = text[1:]
        end = ""
        if text[-1:] in (" ", "\t"):
            end = text[-1]
            text = text[:-1]
        start = len(self.lines[-1]) if self._word < 0 else self._word
        name = "utf-8" if charset == "us-ascii" else charset
        chrome = len(name) + 7
        if chrome + 1 >= self._size:
            raise HeaderParseError("max_line_length is too small to fit an encoded word")
        while text:
            room = self._room()
            if room <= chrome:
                self.lines.append(self._last_space() or " ")
                start = 1
                continue
            count = min(room - chrome, len(text))
            word = _encoded_word(text[:count], name)
            while len(word) > room:
                count -= 1
                word = _encoded_word(text[:count], name)
            self.lines[-1] += word
            text = text[count:]
            if text:
                self.lines.append(" ")
                start = 1
        self.lines[-1] += end
        self._word = start

    def _add_parameters(self, piece: _Piece) -> None:
        self._was_word = False
        for name, value in piece.params:
            if not self.lines[-1].rstrip().endswith(";"):
                self.lines[-1] += ";"
            needed = self._needs(value)
            data = _from_raw(value) if needed == "unknown-8bit" else value.encode()
            text = f"{name}*={needed}''{_percent(data, safe="")}" if needed else f"{name}={_in_quotes(value)}"
            if len(self.lines[-1]) + len(text) + 1 < self._size:
                self.lines[-1] += " " + text
            elif len(text) + 2 <= self._size:
                self.lines.append(" " + text)
            else:
                self._add_sections(name, value, needed or ("utf-8" if self._is_utf8 else "us-ascii"))

    # A long value is written in several sections.
    def _add_sections(self, name: str, value: str, charset: str) -> None:
        first = charset + "''"
        number = 0
        while value:
            chrome = len(name) + len(str(number)) + 3 + len(first)
            if self._size <= chrome + 3:
                # The usual length is right for names that leave no space at all.
                self._size = 78
            most = self._size - chrome - 2
            count = most
            while True:
                part = value[:count]
                data = _from_raw(part) if charset == "unknown-8bit" else part.encode()
                text = _percent(data, safe="")
                if len(text) <= most:
                    break
                count -= 1
            value = value[count:]
            self.lines.append(f" {name}*{number}*={first}{text}{";" if value else ""}")
            first = ""
            number += 1

class Address:
    __module__ = "email.headerregistry"

    def __init__(
        self, display_name: str = "", username: str = "", domain: str = "", addr_spec: str | None = None,
    ) -> None:
        for text in (display_name, username, domain, addr_spec or ""):
            if "\r" in text or "\n" in text:
                raise ValueError("invalid arguments; address parts cannot contain CR or LF")
        if addr_spec:
            if username or domain:
                raise TypeError("addrspec specified when username and/or domain also specified")
            reader = _Addresses(addr_spec)
            found = reader.address_itself()
            if reader.has_more():
                whole = addr_spec[:reader.place()]
                raise ValueError(f"Invalid addr_spec; only '{whole}' could be parsed from '{addr_spec}'")
            for defect in reader.defects:
                raise defect
            username, domain = found.username, found.domain
        self._name = display_name
        self._user = username
        self._domain = domain

    @property
    def display_name(self) -> str:
        return self._name

    @property
    def username(self) -> str:
        return self._user

    @property
    def domain(self) -> str:
        return self._domain

    @property
    def addr_spec(self) -> str:
        user = self._user
        if any([c in _SPECIALS + _SPACES and c != "." for c in user]):
            user = _in_quotes(user)
        return f"{user}@{self._domain}" if self._domain else user or "<>"

    def __repr__(self) -> str:
        return (
            f"{type(self).__name__}(display_name={self._name!r}, username={self._user!r}, domain={self._domain!r})"
        )

    def __str__(self) -> str:
        spec = self.addr_spec
        if not self._name:
            return spec
        return f"{_shown_name(self._name)} <{"" if spec == "<>" else spec}>"

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Address):
            return NotImplemented
        return self._name == other._name and self._user == other._user and self._domain == other._domain

def _shown_name(name: str) -> str:
    return _in_quotes(name) if any([c in _SPECIALS for c in name]) else name

class Group:
    __module__ = "email.headerregistry"

    def __init__(self, display_name: str | None = None, addresses: Iterable[Address] | None = None) -> None:
        self._name = display_name
        self._addresses = tuple(addresses) if addresses else ()

    @property
    def display_name(self) -> str | None:
        return self._name

    @property
    def addresses(self) -> tuple[Address, ...]:
        return self._addresses

    def __repr__(self) -> str:
        # Python leaves out the last parenthesis.
        return f"{type(self).__name__}(display_name={self._name!r}, addresses={self._addresses!r}"

    def __str__(self) -> str:
        name = self._name
        if name is None and len(self._addresses) == 1:
            return str(self._addresses[0])
        shown = ", ".join([str(address) for address in self._addresses])
        return f"{"None" if name is None else _shown_name(name)}:{" " if shown else ""}{shown};"

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Group):
            return NotImplemented
        return self._name == other._name and self._addresses == other._addresses

class _Found:
    def __init__(self, piece: _Piece, username: str, domain: str) -> None:
        self.piece = piece
        self.username = username
        self.domain = domain

# Reads a list of addresses.
class _Addresses:
    def __init__(self, text: str) -> None:
        self._source = text
        self._spot = 0
        self.defects: list[MessageDefect] = []

    def place(self) -> int:
        return self._spot

    def has_more(self) -> bool:
        return self._spot < len(self._source)

    def _peek(self) -> str:
        return self._source[self._spot:self._spot + 1]

    def _refuse(self) -> None:
        RefuseLater(False, "an unusual list of addresses")

    def _spaces(self) -> list[_Piece]:
        start = self._spot
        while self._peek() in (" ", "\t"):
            self._spot += 1
        if self._peek() == "(":
            self._refuse()
        return [_space(self._source[start:self._spot])] if self._spot > start else []

    def _sign(self, kind: str) -> _Piece:
        self._spot += 1
        return _Piece(kind, self._source[self._spot - 1])

    # A name of letters, digits and signs without a meaning.
    def _atext(self) -> _Piece:
        start = self._spot
        while (c := self._peek()) and c not in _SPECIALS and c not in _SPACES:
            self._spot += 1
        if self._spot == start:
            self._refuse()
        return _Piece("atext", self._source[start:self._spot])

    def _quoted(self) -> _Piece:
        parts: list[_Piece] = []
        text: list[str] = []
        self._spot += 1
        while c := self._peek():
            self._spot += 1
            if c == '"':
                RefuseLater(not _has_word("".join(text)), "an encoded word within quotes")
                pieces = _words("".join(text), "ptext")
                return _Piece("bare-quoted-string", _in_quotes("".join(text)), pieces)
            if c == "\\" and self._peek():
                c = self._peek()
                self._spot += 1
            text.append(c)
        self._refuse()
        return _joined("bare-quoted-string", parts)

    # A word of a name with the spaces around it.
    def _name_word(self, before: list[_Piece]) -> _Piece:
        if self._peek() == '"':
            quoted = self._quoted()
            return _joined("quoted-string", [*before, quoted, *self._spaces()])
        rest = self._source[self._spot:]
        word = _next_word(rest) if rest.startswith("=?") else None
        if word is None:
            return _joined("atom", [*before, self._atext(), *self._spaces()])
        text, after = word
        if after and after[0] not in _SPACES:
            self.defects.append(InvalidHeaderDefect("missing trailing whitespace after encoded-word"))
        self._spot = len(self._source) - len(after)
        spaces = self._spaces()
        rest = self._source[self._spot:]
        if spaces and rest.startswith("=?") and _next_word(rest) is not None:
            spaces = [_Piece("fws", "")]
        return _joined("atom", [*before, _joined("encoded-word", _words(text, "vtext")), *spaces])

    # The name of somebody, and how it is read.
    def _name(self, before: list[_Piece]) -> tuple[_Piece, str]:
        words: list[_Piece] = []
        while (c := self._peek()) and c not in "<:":
            if c == "." and words:
                self.defects.append(ObsoleteHeaderDefect("period in 'phrase'"))
                words.append(self._sign("dot"))
                before = self._spaces()
                if before and self._peek() in ("<", ":", ""):
                    self._refuse()
            else:
                words.append(self._name_word(before))
                before = []
        name = _joined("display-name", words)
        return name, "".join([self._meaning(word) for word in words]).strip(" ")

    def _meaning(self, piece: _Piece) -> str:
        if piece.kind == "cfws":
            return " "
        if piece.kind == "bare-quoted-string" or piece.kind == "encoded-word":
            return "".join([part.text for part in piece.parts or []])
        return piece.text if piece.parts is None else "".join([self._meaning(part) for part in piece.parts])

    # A name with dots in it.
    def _dotted(self, before: list[_Piece]) -> tuple[_Piece, str]:
        parts = [self._atext()]
        while self._peek() == ".":
            parts.append(self._sign("dot"))
            parts.append(self._atext())
        name = _joined("dot-atom-text", parts)
        return _joined("dot-atom", [*before, name, *self._spaces()]), name.text

    # `name@place`.
    def _spec(self, before: list[_Piece]) -> _Found:
        if self._peek() == '"':
            quoted = self._quoted()
            local = _joined("quoted-string", [*before, quoted, *self._spaces()])
            username = "".join([part.text for part in quoted.parts or []])
        else:
            local, username = self._dotted(before)
        parts = [_joined("local-part", [local], False)]
        if self._peek() != "@":
            if self._peek() not in ("", ",", ">", ";"):
                self._refuse()
            self.defects.append(InvalidHeaderDefect("addr-spec local part with no domain"))
            return _Found(_joined("addr-spec", parts, False), username, "")
        if local.text[-1] in _SPACES:
            self._refuse()
        parts.append(self._sign("address-at-symbol"))
        spaces = self._spaces()
        if spaces:
            self._refuse()
        if self._peek() == "[":
            end = self._source.find("]", self._spot) + 1
            if end == 0:
                self._refuse()
            domain = self._source[self._spot:end]
            self._spot = end
            literal = _joined("domain-literal", [_Piece("ptext", domain), *self._spaces()], False)
            parts.append(_joined("domain", [literal], False))
        else:
            place, domain = self._dotted([])
            parts.append(_joined("domain", [place], False))
        return _Found(_joined("addr-spec", parts, False), username, domain)

    def address_itself(self) -> _Found:
        before = self._spaces()
        if not self._peek():
            raise _odd("", "local-part")
        return self._spec(before)

    # `<name@place>`.
    def _in_angles(self, before: list[_Piece]) -> _Found:
        parts = [*before, self._sign("angle-addr-start")]
        username = domain = ""
        if self._peek() == ">":
            self.defects.append(InvalidHeaderDefect("null addr-spec in angle-addr"))
        else:
            found = self._spec(self._spaces())
            parts.append(found.piece)
            username, domain = found.username, found.domain
        if self._peek() != ">":
            self._refuse()
        parts.append(self._sign("angle-addr-end"))
        parts.extend(self._spaces())
        return _Found(_joined("angle-addr", parts, False), username, domain)

    # What comes next that isn't in quotes: the start of an address in `<>`, the end of a name, or
    # something else.
    def _form(self) -> str:
        at = self._spot
        is_quoted = False
        while at < len(self._source):
            c = self._source[at]
            if c == "\\":
                at += 1
            elif c == '"':
                is_quoted = not is_quoted
            elif not is_quoted and c in "<:@,;":
                return c
            at += 1
        return ""

    def _mailbox(self, before: list[_Piece]) -> tuple[_Piece, Address]:
        if self._form() != "<":
            found = self._spec(before)
            return _joined("mailbox", [found.piece]), Address("", found.username, found.domain)
        parts: list[_Piece] = []
        name = ""
        if self._peek() != "<":
            piece, name = self._name(before)
            parts.append(piece)
            before = []
        found = self._in_angles(before)
        parts.append(found.piece)
        address = Address(name, found.username, found.domain)
        return _joined("mailbox", [_joined("name-addr", parts)]), address

    def _group(self, before: list[_Piece]) -> tuple[_Piece, Group]:
        piece, name = self._name(before)
        parts = [piece, self._sign("group-display-name-terminator")]
        inner = self._spaces()
        addresses: list[Address] = []
        spaces: list[_Piece] = []
        while self._peek() not in (";", ""):
            mailbox, address = self._mailbox(spaces)
            inner.append(mailbox)
            addresses.append(address)
            if self._peek() == ",":
                inner.append(self._comma())
                spaces = self._spaces()
        if self._peek() != ";":
            self._refuse()
        if addresses:
            parts.append(_joined("group-list", [_joined("mailbox-list", inner)]))
        elif inner:
            parts.append(_joined("group-list", inner))
        parts.append(self._sign("group-terminator"))
        parts.extend(self._spaces())
        return _joined("group", parts), Group(name, addresses)

    def _comma(self) -> _Piece:
        self._spot += 1
        return _Piece("list-separator", ",", None, False, False)

    def all(self) -> tuple[_Piece, list[Group]]:
        parts: list[_Piece] = []
        groups: list[Group] = []
        while self.has_more():
            before = self._spaces()
            if self._peek() in ("", ","):
                self._refuse()
            if self._form() == ":":
                piece, group = self._group(before)
            else:
                piece, address = self._mailbox(before)
                group = Group(None, [address])
            parts.append(_joined("address", [piece]))
            groups.append(group)
            if self._peek() == ",":
                parts.append(self._comma())
            elif self.has_more():
                self._refuse()
        return _joined("address-list", parts), groups

# The value of a header and what is known about it.
class BaseHeader(_str):
    __module__ = "email.headerregistry"
    max_count: int | None = None
    _header_name: str
    _defects: tuple[MessageDefect, ...]
    _piece: _Piece

    @property
    def name(self) -> str:
        return self._header_name

    @property
    def defects(self) -> tuple[MessageDefect, ...]:
        return self._defects

    def _fill(self, name: str, piece: _Piece, defects: list[MessageDefect]) -> None:
        self._header_name = name
        self._piece = piece
        self._defects = tuple(defects)

    def fold(self, *, policy: Policy) -> str:
        pieces = [_joined("header-label", [_Piece("header-name", self._header_name), _Piece("header-sep", ":")])]
        if self._piece.parts:
            pieces.append(_space(" "))
        pieces.append(self._piece)
        folder = _Folder(policy.max_line_length, policy._is_utf8)
        folder.fold(pieces)
        return policy.linesep.join(folder.lines) + policy.linesep

class UnstructuredHeader(BaseHeader):
    __module__ = "email.headerregistry"

class UniqueUnstructuredHeader(UnstructuredHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1

class DateHeader(BaseHeader):
    __module__ = "email.headerregistry"
    _moment: datetime.datetime | None

    @property
    def datetime(self) -> datetime.datetime | None:
        return self._moment

class UniqueDateHeader(DateHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1

class AddressHeader(BaseHeader):
    __module__ = "email.headerregistry"
    _groups: tuple[Group, ...]

    @property
    def groups(self) -> tuple[Group, ...]:
        return self._groups

    @property
    def addresses(self) -> tuple[Address, ...]:
        return tuple([address for group in self._groups for address in group.addresses])

class UniqueAddressHeader(AddressHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1

class SingleAddressHeader(AddressHeader):
    __module__ = "email.headerregistry"

    @property
    def address(self) -> Address:
        found = self.addresses
        if len(found) != 1:
            raise ValueError(f"value of single address header {self.name} is not a single address")
        return found[0]

class UniqueSingleAddressHeader(SingleAddressHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1

class MIMEVersionHeader(BaseHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1
    _numbers: tuple[int, int] | None

    @property
    def major(self) -> int | None:
        return None if self._numbers is None else self._numbers[0]

    @property
    def minor(self) -> int | None:
        return None if self._numbers is None else self._numbers[1]

    @property
    def version(self) -> str | None:
        return None if self._numbers is None else f"{self._numbers[0]}.{self._numbers[1]}"

class ParameterizedMIMEHeader(BaseHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1
    _params: dict[str, str]

    @property
    def params(self) -> frozendict[str, str]:
        return frozendict(self._params)

class ContentTypeHeader(ParameterizedMIMEHeader):
    __module__ = "email.headerregistry"
    _main: str
    _sub: str

    @property
    def maintype(self) -> str:
        return self._main

    @property
    def subtype(self) -> str:
        return self._sub

    @property
    def content_type(self) -> str:
        return f"{self._main}/{self._sub}"

class ContentDispositionHeader(ParameterizedMIMEHeader):
    __module__ = "email.headerregistry"
    _disposition: str | None

    @property
    def content_disposition(self) -> str | None:
        return self._disposition

class ContentTransferEncodingHeader(BaseHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1
    _coding: str

    @property
    def cte(self) -> str:
        return self._coding

class MessageIDHeader(BaseHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1

class ReferencesHeader(BaseHeader):
    __module__ = "email.headerregistry"
    max_count: int | None = 1

_KINDS = {
    "subject": "text", "date": "date", "resent-date": "dates", "orig-date": "date", "sender": "sender",
    "resent-sender": "senders", "to": "list", "resent-to": "lists", "cc": "list", "resent-cc": "lists",
    "bcc": "list", "resent-bcc": "lists", "from": "list", "resent-from": "lists", "reply-to": "list",
    "mime-version": "version", "content-type": "type", "content-disposition": "disposition",
    "content-transfer-encoding": "coding", "message-id": "id", "in-reply-to": "ids", "references": "ids",
}

# What a value of any type is as a text.
def _as_text(value: Any) -> str:
    if isinstance(value, str):
        return value
    raise TypeError(f"a header can't have a value of the type '{type(value).__name__}'")

def _made_dates(header: DateHeader, name: str, moment: datetime.datetime | None, defects: list[MessageDefect]) -> None:
    header._moment = moment
    piece = _joined("unstructured", []) if moment is None else _free_text(format_datetime(moment))
    header._fill(name, piece, defects)

def _date_header(name: str, value: Any, is_one: bool) -> DateHeader:
    defects: list[MessageDefect] = []
    moment: datetime.datetime | None = None
    text = ""
    if isinstance(value, datetime.datetime):
        moment = value
    else:
        text = _as_text(value)
        if not text:
            defects.append(HeaderMissingRequiredValue())
        else:
            try:
                moment = parsedate_to_datetime(text)
            except ValueError:
                defects.append(InvalidDateDefect("Invalid date value or format"))
    if moment is not None:
        text = format_datetime(moment)
    header = _UniqueDateHeader(text) if is_one else _DateHeader(text)
    _made_dates(header, name, moment, defects)
    return header

def _address_groups(value: Any) -> list[Group]:
    if isinstance(value, Address):
        return [Group(None, [value])]
    if isinstance(value, Group):
        return [value]
    if isinstance(value, (list, tuple)):
        found: list[Group] = []
        for item in value:
            if isinstance(item, (Address, Group)):
                found.extend(_address_groups(item))
            else:
                _as_text(5 if isinstance(item, str) else item)
        return found
    _as_text(value)
    return []

def _address_header(name: str, value: Any, kind: str) -> AddressHeader:
    defects: list[MessageDefect] = []
    if isinstance(value, str):
        reader = _Addresses(value)
        piece, groups = reader.all()
        defects = reader.defects
    else:
        groups = _address_groups(value)
        reader = _Addresses(", ".join([str(group) for group in groups]))
        piece, _ = reader.all()
    text = _readable(", ".join([str(group) for group in groups]))
    match kind:
        case "sender":
            header: AddressHeader = _UniqueSingleAddressHeader(text)
        case "senders":
            header = _SingleAddressHeader(text)
        case "list":
            header = _UniqueAddressHeader(text)
        case _:
            header = _AddressHeader(text)
    header._groups = tuple(groups)
    header._fill(name, piece, defects)
    return header

def _version_header(name: str, text: str) -> BaseHeader:
    header = _MIMEVersionHeader(text)
    header._numbers = None
    defects: list[MessageDefect] = []
    major, dot, minor = text.partition(".")
    major, minor = major.strip(_SPACES), minor.strip(_SPACES)
    if not text:
        defects.append(HeaderMissingRequiredValue("Missing MIME version number (eg: 1.0)"))
    elif major.isdecimal() and minor.isdecimal():
        header._numbers = int(major), int(minor)
    elif major.isdecimal() and not dot:
        defects.append(InvalidHeaderDefect("Incomplete MIME version; found only major number"))
    else:
        RefuseLater(False, "an unusual version of MIME")
    header._fill(name, _joined("mime-version", _words(text, "digits")), defects)
    return header

def _coding_header(name: str, text: str) -> BaseHeader:
    header = _ContentTransferEncodingHeader(text)
    defects: list[MessageDefect] = []
    word = text.strip(_SPACES)
    header._coding = word.lower() or "7bit"
    if not word:
        RefuseLater(not text, "an unusual coding of a message")
        defects.append(HeaderMissingRequiredValue("Missing content transfer encoding"))
    RefuseLater(not any([c in _NOT_IN_TOKENS for c in word]), "an unusual coding of a message")
    parts = [_joined("token", _words(text, "ttext"))] if text else []
    header._fill(name, _joined("content-transfer-encoding", parts), defects)
    return header

# The ids of messages in `<>`.
def _id_pieces(text: str) -> list[_Piece] | None:
    pieces: list[_Piece] = []
    rest = text
    while rest:
        start = len(rest) - len(rest.lstrip(_SPACES))
        end = rest.find(">") + 1
        inner = rest[start + 1:end - 1]
        left, at, right = inner.partition("@")
        is_good = at != "" and all([_is_dotted(side) for side in (left, right)])
        if rest[start:start + 1] != "<" or not is_good:
            return None
        parts = [_space(rest[:start])] if start else []
        sides = [_joined("dot-atom-text", _dotted_pieces(side)) for side in (left, right)]
        parts.extend([_Piece("msg-id-start", "<"), sides[0], _Piece("address-at-symbol", "@"), sides[1]])
        parts.append(_Piece("msg-id-end", ">"))
        rest = rest[end:]
        after = rest.lstrip(_SPACES)
        if after != rest:
            parts.append(_space(rest[:len(rest) - len(after)]))
        pieces.append(_joined("msg-id", parts, False))
        rest = after
    return pieces

# The names in a text and the dots between them.
def _dotted_pieces(text: str) -> list[_Piece]:
    pieces: list[_Piece] = []
    for part in text.split("."):
        if pieces:
            pieces.append(_Piece("dot", "."))
        pieces.append(_Piece("atext", part))
    return pieces

def _is_dotted(text: str) -> bool:
    return all([part != "" and not any([c in _SPECIALS + _SPACES for c in part]) for part in text.split(".")])

def _id_header(name: str, text: str, is_one: bool) -> BaseHeader:
    header: BaseHeader = _MessageIDHeader(text) if is_one else _ReferencesHeader(text)
    defects: list[MessageDefect] = []
    pieces = _id_pieces(text)
    if pieces is None or is_one and len(pieces) != 1:
        RefuseLater("<" not in text and ">" not in text, "an unusual id of a message")
        problem = _odd(text, "msg-id")
        defects.append(InvalidHeaderDefect(f"Invalid msg-id: {problem!r}"))
        pieces = [_Piece("invalid-message-id", text, _words(text, "utext"), True, False)] if text else []
    header._fill(name, _joined("message-id-list", pieces, not is_one), defects)
    return header

# The parameters of a header after the first semicolon.
def _parameters(text: str, defects: list[MessageDefect]) -> tuple[_Piece, dict[str, str]]:
    found: dict[str, list[tuple[int, str, str | None]]] = {}
    at = 0
    while at < len(text):
        start = at
        while at < len(text) and text[at] not in "=;":
            at += 1
        name = text[start:at].strip(_SPACES)
        if at == len(text) or text[at] == ";":
            if name:
                RefuseLater(_is_token(name), "an unusual parameter of a header")
                shown = text[start:at]
                defects.append(InvalidHeaderDefect(f"Parameter contains name ({shown}) but no value"))
                found.setdefault(name, []).append((0, "", None))
            at += 1
            continue
        is_apart = text[at - 1] in _SPACES
        at += 1
        while at < len(text) and text[at] in _SPACES:
            at += 1
        start = at
        if text[at:at + 1] == '"':
            parts: list[str] = []
            at += 1
            while at < len(text) and text[at] != '"':
                if text[at] == "\\":
                    at += 1
                parts.append(text[at:at + 1])
                at += 1
            RefuseLater(at < len(text), "a parameter with an open quote")
            at += 1
            value = "".join(parts)
            RefuseLater("=?" not in value, "an encoded word in a parameter of a header")
        else:
            while at < len(text) and text[at] not in "; \t":
                at += 1
            value = text[start:at]
            RefuseLater(_is_token(value), "an unusual parameter of a header")
        while at < len(text) and text[at] in _SPACES:
            at += 1
        RefuseLater(at >= len(text) or text[at] == ";", "an unusual parameter of a header")
        at += 1
        key, star, rest = name.partition("*")
        RefuseLater(not star or not is_apart, "an unusual parameter of a header")
        is_encoded = rest.endswith("*") or star != "" and rest == ""
        section = rest.removesuffix("*")
        RefuseLater(_is_token(key) and (not section or section.isdecimal()), "an unusual parameter of a header")
        number = int(section) if section else 0
        found.setdefault(key, []).append((number, value, name if is_encoded else None))
    ordered = [(key, _in_order(sections, defects)) for key, sections in found.items()]
    params = [(key, _joined_sections(sections, defects)) for key, sections in ordered]
    shown = "; ".join([f"{key}={_in_quotes(value)}" if value else key for key, value in params])
    piece = _Piece("parameters", " " + shown if shown else "", [], False)
    piece.params = params
    return piece, {_readable(key).lower(): _readable(value) for key, value in params}

def _is_token(text: str) -> bool:
    return text != "" and not any([c in _NOT_IN_TOKENS and c not in "/?=" for c in text])

# The sections of a parameter by their numbers. Only the first plain one counts.
def _in_order(
    sections: list[tuple[int, str, str | None]], defects: list[MessageDefect],
) -> list[tuple[int, str, str | None]]:
    ordered = sorted(sections, key=lambda section: section[0])
    if len(ordered) > 1 and ordered[0][2] is None and ordered[1][0] == 0:
        defects.append(InvalidHeaderDefect("duplicate parameter name; duplicate(s) ignored"))
        return ordered[:1]
    return ordered

# The value that the sections of a parameter have together.
def _joined_sections(sections: list[tuple[int, str, str | None]], defects: list[MessageDefect]) -> str:
    charset = "us-ascii"
    parts: list[str] = []
    for number, value, name in sections:
        if number != len(parts):
            if name is None:
                defects.append(InvalidHeaderDefect("duplicate parameter name; duplicate ignored"))
                continue
            defects.append(InvalidHeaderDefect("inconsistent RFC2231 parameter numbering"))
        if name is None:
            parts.append(value)
            continue
        if number == 0:
            marks = value.split("'", 2)
            if len(marks) == 3:
                charset, value = marks[0], marks[2]
            else:
                RefuseLater("'" not in value, "an unusual parameter of a header")
                defects.append(InvalidHeaderDefect("Missing required charset/lang delimiters"))
        data = _from_percent(value)
        try:
            text = _decoded_or_raw(data, charset or "us-ascii")
        except LookupError:
            text = _with_raw(data)
        if _has_raw(text):
            defects.append(UndecodableBytesDefect())
        parts.append(text)
    return "".join(parts)

def _token_pieces(text: str) -> _Piece:
    return _joined("token", _words(text, "ttext"))

def _type_header(name: str, text: str) -> BaseHeader:
    defects: list[MessageDefect] = []
    main, sub = "text", "plain"
    params: dict[str, str] = {}
    pieces: list[_Piece] = []
    first, semicolon, rest = text.partition(";")
    left, slash, right = first.partition("/")
    if not text:
        defects.append(HeaderMissingRequiredValue("Missing content type specification"))
    elif not slash and _is_token(left.strip(_SPACES)) and not semicolon:
        defects.append(InvalidHeaderDefect("Invalid content type"))
        pieces = [_Piece("text", text, _words(text, "utext"))]
    else:
        main, sub = left.strip(_SPACES).lower(), right.strip(_SPACES).lower()
        is_good = _is_token(main) and _is_token(sub) and "/" not in sub
        RefuseLater(is_good, "an unusual type of a message")
        pieces = [_token_pieces(left), _Piece("content-type-separator", "/"), _token_pieces(right)]
        if semicolon:
            pieces.append(_Piece("parameter-separator", ";"))
            piece, params = _parameters(rest, defects)
            pieces.append(piece)
    header = _ContentTypeHeader(_readable("".join([piece.text for piece in pieces])))
    header._main = main
    header._sub = sub
    header._params = params
    header._fill(name, _Piece("content-type", str(header), pieces, False), defects)
    return header

def _disposition_header(name: str, text: str) -> BaseHeader:
    defects: list[MessageDefect] = []
    params: dict[str, str] = {}
    pieces: list[_Piece] = []
    first, semicolon, rest = text.partition(";")
    kind = first.strip(_SPACES).lower()
    if not text:
        defects.append(HeaderMissingRequiredValue("Missing content disposition"))
    else:
        RefuseLater(_is_token(kind), "an unusual disposition of a message")
        pieces = [_token_pieces(first)]
        if semicolon:
            pieces.append(_Piece("parameter-separator", ";"))
            piece, params = _parameters(rest, defects)
            pieces.append(piece)
    header = _ContentDispositionHeader(_readable("".join([piece.text for piece in pieces])))
    header._disposition = kind or None
    header._params = params
    header._fill(name, _Piece("content-disposition", str(header), pieces, False), defects)
    return header

# The classes of the headers themselves.
class _UnstructuredHeader(UnstructuredHeader):
    __module__ = "email.headerregistry"

class _UniqueUnstructuredHeader(UniqueUnstructuredHeader):
    __module__ = "email.headerregistry"

class _DateHeader(DateHeader):
    __module__ = "email.headerregistry"

class _UniqueDateHeader(UniqueDateHeader):
    __module__ = "email.headerregistry"

class _AddressHeader(AddressHeader):
    __module__ = "email.headerregistry"

class _UniqueAddressHeader(UniqueAddressHeader):
    __module__ = "email.headerregistry"

class _SingleAddressHeader(SingleAddressHeader):
    __module__ = "email.headerregistry"

class _UniqueSingleAddressHeader(UniqueSingleAddressHeader):
    __module__ = "email.headerregistry"

class _MIMEVersionHeader(MIMEVersionHeader):
    __module__ = "email.headerregistry"

class _ContentTypeHeader(ContentTypeHeader):
    __module__ = "email.headerregistry"

class _ContentDispositionHeader(ContentDispositionHeader):
    __module__ = "email.headerregistry"

class _ContentTransferEncodingHeader(ContentTransferEncodingHeader):
    __module__ = "email.headerregistry"

class _MessageIDHeader(MessageIDHeader):
    __module__ = "email.headerregistry"

class _ReferencesHeader(ReferencesHeader):
    __module__ = "email.headerregistry"

def _made_header(name: str, value: Any) -> BaseHeader:
    kind = _KINDS.get(name.lower(), "")
    match kind:
        case "date" | "dates":
            return _date_header(name, value, kind == "date")
        case "sender" | "senders" | "list" | "lists":
            return _address_header(name, value, kind)
    text = _as_text(value)
    match kind:
        case "version":
            return _version_header(name, text)
        case "type":
            return _type_header(name, text)
        case "disposition":
            return _disposition_header(name, text)
        case "coding":
            return _coding_header(name, text)
        case "id" | "ids":
            return _id_header(name, text, kind == "id")
    piece = _free_text(text)
    shown = _readable(piece.text)
    header: BaseHeader = _UniqueUnstructuredHeader(shown) if kind else _UnstructuredHeader(shown)
    header._fill(name, piece, [])
    return header

def _max_count(name: str) -> int | None:
    kind = _KINDS.get(name.lower(), "")
    return None if kind in ("", "dates", "senders", "lists") else 1

class HeaderRegistry:
    __module__ = "email.headerregistry"

    def __call__(self, name: str, value: Any) -> BaseHeader:
        return _made_header(name, value)
