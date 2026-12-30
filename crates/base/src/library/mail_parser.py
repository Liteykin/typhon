# Reads messages. Nothing is an error unless the policy says so: what is wrong with a message is in
# its `defects`.
from builtins.mail import Message, Policy, compat32
from collections.abc import Callable
from email.charset import _with_raw
from email.errors import CloseBoundaryNotFoundDefect, FirstHeaderLineIsContinuationDefect, InvalidHeaderDefect
from email.errors import InvalidMultipartContentTransferEncodingDefect, MisplacedEnvelopeHeaderDefect
from email.errors import MissingHeaderBodySeparatorDefect, MultipartInvariantViolationDefect
from email.errors import NoBoundaryInMultipartDefect, StartBoundaryNotFoundDefect
from typing import Protocol

def RefuseLater(allowed: bool, text: str) -> None: ...

class _Makes[M: Message](Protocol):
    def _new_message(self) -> M: ...
    def _itself(self) -> Policy: ...

class _ReadsText(Protocol):
    def read(self, size: int = -1, /) -> str: ...

class _ReadsBytes(Protocol):
    def read(self, size: int = -1, /) -> bytes: ...

# The lines of a text with their ends, which are `\n`, `\r` or both of them.
def _lines_with_ends(text: str) -> list[str]:
    if "\r" not in text:
        lines = [line + "\n" for line in text.split("\n")]
        last = lines.pop()
        return lines if last == "\n" else [*lines, last[:-1]]
    lines: list[str] = []
    start = 0
    while start < len(text):
        newline = text.find("\n", start)
        end = text.find("\r", start, len(text) if newline < 0 else newline) + 1
        if end == newline and end > 0 or end == 0:
            end = newline + 1
        if end == 0:
            end = len(text)
        lines.append(text[start:end])
        start = end
    return lines

def _without_end(line: str) -> str:
    if line.endswith("\r\n"):
        return line[:-2]
    return line[:-1] if line.endswith(("\n", "\r")) else line

# Whether a line has the name of a header at its start, or belongs to the header before it.
def _is_in_headers(line: str) -> bool:
    if line[:1] in (" ", "\t") or line.startswith("From "):
        return True
    name, colon, _ = line.partition(":")
    return colon != "" and all(["!" <= c <= "~" for c in name])

class _Reader:
    def __init__(self, text: str, policy: Policy, make: Callable[[], Message]) -> None:
        self._lines = _lines_with_ends(text)
        self._at = 0
        self._policy = policy
        self._make = make
        # What ends the parts that are open: the line before the next one, or an empty line.
        self._ends: list[str] = []

    # Whether a line is `--name` or `--name--`, with nothing but spaces after it.
    def _is_mark(self, line: str, mark: str) -> bool:
        if not line.startswith(mark):
            return False
        rest = _without_end(line[len(mark):]).removeprefix("--")
        return not rest.strip(" \t")

    def _is_end(self, line: str) -> bool:
        for mark in self._ends:
            if self._is_mark(line, mark) if mark else line[0] in "\r\n":
                return True
        return False

    # The next line, or an empty text at the end of what is read now.
    def _next(self) -> str:
        if self._at == len(self._lines):
            return ""
        line = self._lines[self._at]
        if self._ends and self._is_end(line):
            return ""
        self._at += 1
        return line

    def _rest(self) -> str:
        start = self._at
        if not self._ends:
            self._at = len(self._lines)
        else:
            while self._next():
                pass
        return "".join(self._lines[start:self._at])

    def read(self, message: Message, only_headers: bool) -> None:
        self._read_headers(message)
        if only_headers:
            message._payload = self._rest()
            return
        kind = message.get_content_type()
        main = message.get_content_maintype()
        if kind == "message/delivery-status":
            self._read_blocks(message)
        elif main == "message":
            message.attach(self._read_new("text/plain"))
        elif main == "multipart":
            self._read_multipart(message)
        else:
            message._payload = self._rest()

    def _read_new(self, default_type: str) -> Message:
        message = self._make()
        message._default_type = default_type
        self.read(message, False)
        return message

    def _read_headers(self, message: Message) -> None:
        found: list[str] = []
        while line := self._next():
            if not _is_in_headers(line):
                if line[0] not in "\r\n":
                    self._policy.handle_defect(message, MissingHeaderBodySeparatorDefect())
                    self._at -= 1
                break
            found.append(line)
        header: list[str] = []
        for number, line in enumerate(found):
            if line[0] in " \t":
                if header:
                    header.append(line)
                else:
                    self._policy.handle_defect(message, FirstHeaderLineIsContinuationDefect(line))
                continue
            if header:
                message.set_raw(*self._policy.header_source_parse(header))
                header = []
            if line.startswith("From "):
                if number == 0:
                    message._first_line = _without_end(line)
                elif number == len(found) - 1:
                    # This is the first line of a body without an empty line before it.
                    self._give_back(line)
                    return
                else:
                    message.defects.append(MisplacedEnvelopeHeaderDefect(line))
            elif line[0] == ":":
                message.defects.append(InvalidHeaderDefect("Missing header name."))
            else:
                header = [line]
        if header:
            message.set_raw(*self._policy.header_source_parse(header))

    def _give_back(self, line: str) -> None:
        self._at -= 1
        self._lines[self._at] = line

    # Headers in blocks with empty lines between them.
    def _read_blocks(self, message: Message) -> None:
        while True:
            self._ends.append("")
            message.attach(self._read_new("text/plain"))
            self._ends.pop()
            self._next()
            if not self._next():
                break
            self._at -= 1

    def _read_multipart(self, message: Message) -> None:
        boundary = message.get_boundary()
        if boundary is None:
            self._policy.handle_defect(message, NoBoundaryInMultipartDefect())
            message._payload = self._rest()
            return
        if str(message.get("content-transfer-encoding", "8bit")).lower() not in ("7bit", "8bit", "binary"):
            self._policy.handle_defect(message, InvalidMultipartContentTransferEncodingDefect())
        mark = f"--{boundary}"
        before: list[str] = []
        is_open = is_closed = False
        default_type = "message/rfc822" if message.get_content_type() == "multipart/digest" else "text/plain"
        while line := self._next():
            if not self._is_mark(line, mark):
                before.append(line)
                continue
            if line.startswith(mark + "--"):
                is_closed = True
                break
            if not is_open and before:
                before[-1] = _without_end(before[-1])
                message.preamble = "".join(before)
            is_open = True
            while (line := self._next()) and self._is_mark(line, mark):
                pass
            if line:
                self._at -= 1
            self._ends.append(mark)
            part = self._read_new(default_type)
            message.attach(part)
            self._ends.pop()
            self._cut_end(part)
        if not is_open:
            self._policy.handle_defect(message, StartBoundaryNotFoundDefect())
            message._payload = "".join(before)
            message.epilogue = ""
            self._rest()
        elif not is_closed:
            self._policy.handle_defect(message, CloseBoundaryNotFoundDefect())
        else:
            message.epilogue = self._rest()

    # The line before the end of a part ends where the end starts.
    def _cut_end(self, part: Message) -> None:
        while part.get_content_maintype() == "message" and isinstance(part._payload, list) and part._payload:
            part = part._payload[-1]
        if part.get_content_maintype() == "multipart":
            if part.epilogue is not None:
                part.epilogue = _without_end(part.epilogue) if part.epilogue else None
        elif isinstance(part._payload, str):
            part._payload = _without_end(part._payload)

def _read_into(message: Message, text: str, policy: Policy, make: Callable[[], Message], only_headers: bool) -> None:
    message.policy = policy
    _Reader(text, policy, make).read(message, only_headers)
    if not only_headers and message.get_content_maintype() == "multipart" and not message.is_multipart():
        policy.handle_defect(message, MultipartInvariantViolationDefect())

def _read_as[M: Message](text: str, policy: Policy, make: Callable[[], M], only_headers: bool) -> M:
    def make_part() -> Message:
        part = make()
        part.policy = policy
        return part
    message = make()
    _read_into(message, text, policy, make_part, only_headers)
    return message

def _read_message(text: str, policy: Policy, only_headers: bool) -> Message:
    message = policy._new_message()
    _read_into(message, text, policy, policy._new_message, only_headers)
    return message

def _all_text(source: _ReadsText) -> str:
    parts: list[str] = []
    while part := source.read(8192):
        parts.append(part)
    return "".join(parts)

# A file of bytes is read like a file of text, which has only one kind of ends for lines.
def _all_bytes(source: _ReadsBytes) -> str:
    parts: list[bytes] = []
    while part := source.read(8192):
        parts.append(part)
    return _with_raw(b"".join(parts)).replace("\r\n", "\n").replace("\r", "\n")

class FeedParser:
    __module__ = "email.feedparser"

    def __init__(self, *, policy: Policy = compat32) -> None:
        self.policy = policy
        self._found: list[str] = []

    def feed(self, data: str) -> None:
        RefuseLater(not self.policy.raise_on_defect, "reading a message in parts with a policy that raises defects")
        self._found.append(data)

    def _text(self) -> str:
        text = "".join(self._found)
        self._found = []
        return text

    def close(self) -> Message:
        return _read_message(self._text(), self.policy, False)

def FeedParser[M: Message](*, policy: _Makes[M]) -> _FeedParserFor[M]:
    return _FeedParserFor(policy._new_message, policy._itself())

def FeedParser[M: Message](_factory: Callable[[], M], *, policy: Policy = compat32) -> _FeedParserFor[M]:
    return _FeedParserFor(_factory, policy)

class BytesFeedParser:
    __module__ = "email.feedparser"

    def __init__(self, *, policy: Policy = compat32) -> None:
        self.policy = policy
        self._found: list[bytes] = []

    def feed(self, data: bytes) -> None:
        RefuseLater(not self.policy.raise_on_defect, "reading a message in parts with a policy that raises defects")
        self._found.append(data)

    def _text(self) -> str:
        text = _with_raw(b"".join(self._found))
        self._found = []
        return text

    def close(self) -> Message:
        return _read_message(self._text(), self.policy, False)

def BytesFeedParser[M: Message](*, policy: _Makes[M]) -> _BytesFeedParserFor[M]:
    return _BytesFeedParserFor(policy._new_message, policy._itself())

def BytesFeedParser[M: Message](_factory: Callable[[], M], *, policy: Policy = compat32) -> _BytesFeedParserFor[M]:
    return _BytesFeedParserFor(_factory, policy)

class Parser:
    __module__ = "email.parser"

    def __init__(self, *, policy: Policy = compat32) -> None:
        self.policy = policy

    def parse(self, fp: _ReadsText, headersonly: bool = False) -> Message:
        return _read_message(_all_text(fp), self.policy, headersonly)

    def parsestr(self, text: str, headersonly: bool = False) -> Message:
        return _read_message(text, self.policy, headersonly)

def Parser[M: Message](*, policy: _Makes[M]) -> _ParserFor[M]:
    return _ParserFor(policy._new_message, policy._itself(), False)

def Parser[M: Message](_class: Callable[[], M], *, policy: Policy = compat32) -> _ParserFor[M]:
    return _ParserFor(_class, policy, False)

class HeaderParser(Parser):
    __module__ = "email.parser"

    def parse(self, fp: _ReadsText, headersonly: bool = True) -> Message:
        return _read_message(_all_text(fp), self.policy, True)

    def parsestr(self, text: str, headersonly: bool = True) -> Message:
        return _read_message(text, self.policy, True)

def HeaderParser[M: Message](*, policy: _Makes[M]) -> _ParserFor[M]:
    return _ParserFor(policy._new_message, policy._itself(), True)

def HeaderParser[M: Message](_class: Callable[[], M], *, policy: Policy = compat32) -> _ParserFor[M]:
    return _ParserFor(_class, policy, True)

class BytesParser:
    __module__ = "email.parser"

    def __init__(self, *, policy: Policy = compat32) -> None:
        self.policy = policy

    def parse(self, fp: _ReadsBytes, headersonly: bool = False) -> Message:
        return _read_message(_all_bytes(fp), self.policy, headersonly)

    def parsebytes(self, text: bytes | bytearray, headersonly: bool = False) -> Message:
        return _read_message(_with_raw(bytes(text)), self.policy, headersonly)

def BytesParser[M: Message](*, policy: _Makes[M]) -> _BytesParserFor[M]:
    return _BytesParserFor(policy._new_message, policy._itself(), False)

def BytesParser[M: Message](_class: Callable[[], M], *, policy: Policy = compat32) -> _BytesParserFor[M]:
    return _BytesParserFor(_class, policy, False)

class BytesHeaderParser(BytesParser):
    __module__ = "email.parser"

    def parse(self, fp: _ReadsBytes, headersonly: bool = True) -> Message:
        return _read_message(_all_bytes(fp), self.policy, True)

    def parsebytes(self, text: bytes | bytearray, headersonly: bool = True) -> Message:
        return _read_message(_with_raw(bytes(text)), self.policy, True)

def BytesHeaderParser[M: Message](*, policy: _Makes[M]) -> _BytesParserFor[M]:
    return _BytesParserFor(policy._new_message, policy._itself(), True)

def BytesHeaderParser[M: Message](_class: Callable[[], M], *, policy: Policy = compat32) -> _BytesParserFor[M]:
    return _BytesParserFor(_class, policy, True)

class _FeedParserFor[M: Message](FeedParser):
    def __init__(self, _make: Callable[[], M], _policy: Policy) -> None:
        super().__init__(policy=_policy)
        self._make = _make

    def close(self) -> M:
        return _read_as(self._text(), self.policy, self._make, False)

class _BytesFeedParserFor[M: Message](BytesFeedParser):
    def __init__(self, _make: Callable[[], M], _policy: Policy) -> None:
        super().__init__(policy=_policy)
        self._make = _make

    def close(self) -> M:
        return _read_as(self._text(), self.policy, self._make, False)

class _ParserFor[M: Message](Parser):
    def __init__(self, _make: Callable[[], M], _policy: Policy, _is_short: bool) -> None:
        super().__init__(policy=_policy)
        self._make = _make
        self._is_short = _is_short

    def parse(self, fp: _ReadsText, headersonly: bool = False) -> M:
        return _read_as(_all_text(fp), self.policy, self._make, headersonly or self._is_short)

    def parsestr(self, text: str, headersonly: bool = False) -> M:
        return _read_as(text, self.policy, self._make, headersonly or self._is_short)

class _BytesParserFor[M: Message](BytesParser):
    def __init__(self, _make: Callable[[], M], _policy: Policy, _is_short: bool) -> None:
        super().__init__(policy=_policy)
        self._make = _make
        self._is_short = _is_short

    def parse(self, fp: _ReadsBytes, headersonly: bool = False) -> M:
        return _read_as(_all_bytes(fp), self.policy, self._make, headersonly or self._is_short)

    def parsebytes(self, text: bytes | bytearray, headersonly: bool = False) -> M:
        return _read_as(_with_raw(bytes(text)), self.policy, self._make, headersonly or self._is_short)
