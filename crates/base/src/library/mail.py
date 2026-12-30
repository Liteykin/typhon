# Later: Policy.message_factory Compat32.message_factory
# Messages with headers and a body, how they are read and how they are written. Bytes that no
# character set explains are the characters that `email.charset` has for them.
import random
import time
from base64 import b64decode
from binascii import Error as _Base64Error, a2b_uu
from collections.abc import Callable, Iterator
from copy import copy as _copied
from email.charset import Charset, UNKNOWN8BIT, _from_raw, _has_raw, _with_raw
from email.errors import CloseBoundaryNotFoundDefect, FirstHeaderLineIsContinuationDefect, HeaderParseError
from email.errors import HeaderWriteError, InvalidBase64CharactersDefect, InvalidBase64LengthDefect
from email.errors import InvalidBase64PaddingDefect, InvalidHeaderDefect, InvalidMultipartContentTransferEncodingDefect
from email.errors import MessageDefect, MisplacedEnvelopeHeaderDefect, MissingHeaderBodySeparatorDefect
from email.errors import MultipartInvariantViolationDefect, NoBoundaryInMultipartDefect, StartBoundaryNotFoundDefect
from email.header import Header
from email.utils import collapse_rfc2231_value, decode_params, encode_rfc2231, quote, unquote
from quopri import decodestring as _unquoted_bytes
from typing import Any, Protocol, Self

def RefuseLater(allowed: bool, text: str) -> None: ...

type _Value = str | tuple[str | None, str | None, str]

class _TakesText(Protocol):
    def write(self, text: str, /) -> object: ...

class _TakesBytes(Protocol):
    def write(self, data: bytes, /) -> object: ...

def _checked_name(name: str) -> None:
    text = name.removesuffix("\n")
    if not text or any([not "!" <= c <= "~" or c == ":" for c in text]):
        raise ValueError(f"Header field name contains invalid characters: {name!r}")

# How messages are read and written.
class Policy:
    __module__ = "email._policybase"

    def __init__(
        self, *, max_line_length: int | None = -1, linesep: str | None = None, cte_type: str | None = None,
        raise_on_defect: bool | None = None, mangle_from_: bool | None = None,
        verify_generated_headers: bool | None = None,
    ) -> None:
        self._length: int | None = 78
        self._linesep = "\n"
        self._cte_type = "8bit"
        self._raises = False
        self._mangles = False
        self._verifies = True
        self._is_utf8 = False
        # What was given, as it is shown.
        self._given: dict[str, str] = {}
        self._take(max_line_length, linesep, cte_type, raise_on_defect, mangle_from_, verify_generated_headers)

    def _take(
        self, length: int | None, linesep: str | None, cte_type: str | None, raises: bool | None,
        mangles: bool | None, verifies: bool | None,
    ) -> None:
        if raises is not None:
            self._raises = raises
            self._given["raise_on_defect"] = repr(raises)
        if linesep is not None:
            self._linesep = linesep
            self._given["linesep"] = repr(linesep)
        if cte_type is not None:
            self._cte_type = cte_type
            self._given["cte_type"] = repr(cte_type)
        if length is None or length >= 0:
            self._length = length
            self._given["max_line_length"] = repr(length)
        if mangles is not None:
            self._mangles = mangles
            self._given["mangle_from_"] = repr(mangles)
        if verifies is not None:
            self._verifies = verifies
            self._given["verify_generated_headers"] = repr(verifies)

    # Takes what another policy was given.
    def _take_from(self, other: Policy) -> None:
        given = other._given
        self._take(
            other._length if "max_line_length" in given else -1,
            other._linesep if "linesep" in given else None,
            other._cte_type if "cte_type" in given else None,
            other._raises if "raise_on_defect" in given else None,
            other._mangles if "mangle_from_" in given else None,
            other._verifies if "verify_generated_headers" in given else None,
        )

    def _twin(self) -> Self:
        twin = _copied(self)
        twin._given = dict(self._given)
        return twin

    def __repr__(self) -> str:
        return f"{type(self).__name__}({", ".join([f"{name}={value}" for name, value in self._given.items()])})"

    @property
    def max_line_length(self) -> int | None:
        return self._length

    @property
    def linesep(self) -> str:
        return self._linesep

    @property
    def cte_type(self) -> str:
        return self._cte_type

    @property
    def raise_on_defect(self) -> bool:
        return self._raises

    @property
    def mangle_from_(self) -> bool:
        return self._mangles

    @property
    def verify_generated_headers(self) -> bool:
        return self._verifies

    def __add__(self, other: Policy) -> Self:
        policy = self._twin()
        policy._take_from(other)
        return policy

    def handle_defect(self, obj: Message, defect: MessageDefect) -> None:
        if self._raises:
            raise defect
        self.register_defect(obj, defect)

    def register_defect(self, obj: Message, defect: MessageDefect) -> None:
        obj.defects.append(defect)

    def header_max_count(self, name: str) -> int | None:
        return None

    def header_source_parse(self, sourcelines: list[str]) -> tuple[str, str]:
        name, _, value = "".join(sourcelines).partition(":")
        return name, value.lstrip(" \t\r\n").rstrip("\r\n")

    def header_store_parse(self, name: str, value: Any) -> tuple[str, Any]:
        raise NotImplementedError

    def header_fetch_parse(self, name: str, value: Any) -> Any:
        raise NotImplementedError

    def fold(self, name: str, value: Any) -> str:
        raise NotImplementedError

    def fold_binary(self, name: str, value: Any) -> bytes:
        raise NotImplementedError

    def _new_message(self) -> Message:
        return Message(self)

    def _itself(self) -> Policy:
        return self

class Compat32(Policy):
    __module__ = "email._policybase"

    def __init__(
        self, *, max_line_length: int | None = -1, linesep: str | None = None, cte_type: str | None = None,
        raise_on_defect: bool | None = None, mangle_from_: bool | None = None,
        verify_generated_headers: bool | None = None,
    ) -> None:
        super().__init__()
        self._mangles = True
        self._take(max_line_length, linesep, cte_type, raise_on_defect, mangle_from_, verify_generated_headers)

    def clone(
        self, *, max_line_length: int | None = -1, linesep: str | None = None, cte_type: str | None = None,
        raise_on_defect: bool | None = None, mangle_from_: bool | None = None,
        verify_generated_headers: bool | None = None,
    ) -> Self:
        policy = self._twin()
        policy._take(max_line_length, linesep, cte_type, raise_on_defect, mangle_from_, verify_generated_headers)
        return policy

    def header_store_parse(self, name: str, value: Any) -> tuple[str, Any]:
        _checked_name(name)
        return name, value

    def header_fetch_parse(self, name: str, value: Any) -> Any:
        if isinstance(value, str) and _has_raw(value):
            return Header(value, UNKNOWN8BIT, header_name=name)
        return value

    def _folded(self, name: str, value: Any, is_raw: bool) -> str:
        if isinstance(value, str):
            if _has_raw(value) and is_raw:
                return f"{name}: {value}{self._linesep}"
            header = Header(value, UNKNOWN8BIT if _has_raw(value) else None, header_name=name)
        elif isinstance(value, Header):
            header = value
        else:
            raise AttributeError(f"'{type(value).__name__}' object has no attribute 'encode'")
        return f"{name}: {header.encode(linesep=self._linesep, maxlinelen=self._length or 0)}{self._linesep}"

    def fold(self, name: str, value: Any) -> str:
        return self._folded(name, value, False)

    def fold_binary(self, name: str, value: Any) -> bytes:
        return _from_raw(self._folded(name, value, self._cte_type != "7bit"))

compat32 = Compat32()

# The parts of a header that semicolons separate, unless they are in quotes.
def _split_header(text: str) -> list[tuple[str, str]]:
    found: list[tuple[str, str]] = []
    start = 0
    while start <= len(text):
        end = text.find(";", start)
        while end >= 0 and (text.count('"', start, end) - text.count('\\"', start, end)) % 2:
            end = text.find(";", end + 1)
        part = text[start:] if end < 0 else text[start:end]
        name, sign, value = part.partition("=")
        found.append((name.strip().lower(), value.strip()) if sign else (part.strip(), ""))
        if end < 0:
            break
        start = end + 1
    return found

def _shown_param(name: str, value: _Value | None, quotes: bool = True) -> str:
    if value is None or value == "":
        return name
    if isinstance(value, tuple):
        charset, language, text = value
        return f"{name}*={encode_rfc2231(text, charset, language)}"
    if not value.isascii():
        return f"{name}*={encode_rfc2231(value, "utf-8", "")}"
    if quotes or any([c in ' ()<>@,;:\\"/[]?=' for c in value]):
        return f'{name}="{quote(value)}"'
    return f"{name}={value}"

def _without_quotes(value: _Value) -> _Value:
    if isinstance(value, str):
        return unquote(value)
    charset, language, text = value
    return charset, language, unquote(text)

def _from_uu(data: bytes) -> bytes:
    lines = data.splitlines()
    at = 0
    while True:
        if at == len(lines):
            raise ValueError("`begin` line not found")
        line = lines[at]
        at += 1
        mode = line[6:].partition(b" ")[0].decode("latin-1").strip()
        if line.startswith(b"begin ") and mode and all([c in "01234567" for c in mode]):
            break
    parts: list[bytes] = []
    for line in lines[at:]:
        if not line:
            raise ValueError("Truncated input")
        if line.strip(b" \t\r\n\f") == b"end":
            break
        try:
            parts.append(a2b_uu(line))
        except _Base64Error:
            # Some programs write longer lines than they should.
            size = ((line[0] - 32 & 63) * 4 + 5) // 3
            parts.append(a2b_uu(line[:size]))
    return b"".join(parts)

class Message:
    __module__ = "email.message"

    def __init__(self, policy: Policy = compat32) -> None:
        self.policy = policy
        self._fields: list[tuple[str, Any]] = []
        self._first_line: str | None = None
        self._payload: str | list[Message] | None = None
        self._charset: Charset | None = None
        self._default_type = "text/plain"
        self.preamble: str | None = None
        self.epilogue: str | None = None
        self.defects: list[MessageDefect] = []

    def __str__(self) -> str:
        return self.as_string()

    def as_string(self, unixfrom: bool = False, maxheaderlen: int | None = 0, policy: Policy | None = None) -> str:
        return _Writer(policy, False, maxheaderlen, False).written(self, unixfrom, None)

    def __bytes__(self) -> bytes:
        return self.as_bytes()

    def as_bytes(self, unixfrom: bool = False, policy: Policy | None = None) -> bytes:
        return _as_bytes(_Writer(policy, False, None, True).written(self, unixfrom, None))

    def is_multipart(self) -> bool:
        return isinstance(self._payload, list)

    def set_unixfrom(self, unixfrom: str) -> None:
        self._first_line = unixfrom

    def get_unixfrom(self) -> str | None:
        return self._first_line

    def attach(self, payload: Message) -> None:
        parts = self._payload
        if parts is None:
            self._payload = [payload]
        elif isinstance(parts, str):
            raise TypeError("Attach is not valid on a message with a non-multipart payload")
        else:
            parts.append(payload)

    # The coding of the body, in small letters.
    def _coding(self) -> str:
        return str(self.get("content-transfer-encoding", "")).strip().lower()

    def get_payload(self, i: int | None = None, decode: bool = False) -> Any:
        payload = self._payload
        if isinstance(payload, list):
            if decode:
                return None
            return payload if i is None else payload[i]
        if i is not None:
            kind = "NoneType" if payload is None else "str"
            raise TypeError(f"Expected list, got <class '{kind}'>")
        if payload is None:
            return None
        if decode:
            return self._decoded(payload)
        return self._readable(payload) if _has_raw(payload) else payload

    # The body without its coding, unless there are parts or nothing.
    def _data(self) -> bytes | None:
        payload = self._payload
        return self._decoded(payload) if isinstance(payload, str) else None

    def _readable(self, payload: str) -> str:
        data = _from_raw(payload)
        try:
            return data.decode(self.get_content_charset("ascii") or "ascii", "replace")
        except LookupError:
            return data.decode("ascii", "replace")

    def _decoded(self, payload: str) -> bytes:
        data = _from_raw(payload) if _has_raw(payload) else payload.encode("raw-unicode-escape")
        coding = self._coding()
        if coding == "quoted-printable":
            return _unquoted_bytes(data)
        if coding == "base64":
            return self._from_base64(b"".join(data.splitlines()))
        if coding in ("x-uuencode", "uuencode", "uue", "x-uue"):
            try:
                return _from_uu(data)
            except ValueError:
                pass
        return data

    def _from_base64(self, data: bytes) -> bytes:
        missing = -len(data) % 4
        try:
            found = b64decode(data + b"=" * missing, validate=True)
            if missing:
                self.policy.handle_defect(self, InvalidBase64PaddingDefect())
            return found
        except _Base64Error:
            pass
        for end in (b"", b"=="):
            try:
                found = b64decode(data + end)
            except _Base64Error:
                continue
            self.policy.handle_defect(self, InvalidBase64CharactersDefect())
            if end:
                self.policy.handle_defect(self, InvalidBase64PaddingDefect())
            return found
        self.policy.handle_defect(self, InvalidBase64LengthDefect())
        return data

    def set_payload(
        self, payload: str | bytes | bytearray | list[Message] | None, charset: str | Charset | None = None,
    ) -> None:
        if isinstance(payload, (bytes, bytearray)):
            self._payload = _with_raw(bytes(payload))
        elif not isinstance(payload, str):
            self._payload = payload
        elif charset is None or _has_raw(payload):
            self._payload = payload
        else:
            kind = Charset(charset) if isinstance(charset, str) else charset
            self._payload = _with_raw(payload.encode(kind.output_charset or "ascii"))
        if charset is not None:
            self.set_charset(charset)

    def set_charset(self, charset: str | Charset | None) -> None:
        if charset is None:
            self.del_param("charset")
            self._charset = None
            return
        kind = Charset(charset) if isinstance(charset, str) else charset
        self._charset = kind
        name = kind.get_output_charset()
        if "MIME-Version" not in self:
            self.add_header("MIME-Version", "1.0")
        if "Content-Type" in self:
            self.set_param("charset", name)
        else:
            self.add_header("Content-Type", "text/plain", charset=name)
        payload = self._payload
        if kind != name and isinstance(payload, str):
            self._set_encoded(kind, payload)
        if "Content-Transfer-Encoding" in self:
            return
        coding = kind._body_coding()
        if coding == "":
            _encode_7or8bit(self)
            return
        payload = self._payload
        if isinstance(payload, str) and payload:
            self._set_encoded(kind, payload)
        self.add_header("Content-Transfer-Encoding", coding)

    def _set_encoded(self, kind: Charset, payload: str) -> None:
        if payload.isascii() or _has_raw(payload):
            data = _from_raw(payload)
        else:
            data = payload.encode(kind.output_charset or "ascii")
        encoded = kind.body_encode(data)
        self._payload = encoded if isinstance(encoded, str) else _with_raw(encoded)

    def get_charset(self) -> Charset | None:
        return self._charset

    def __len__(self) -> int:
        return len(self._fields)

    def __getitem__(self, name: str) -> Any:
        return self.get(name)

    def __setitem__(self, name: str, val: Any) -> None:
        most = self.policy.header_max_count(name)
        if most:
            wanted = name.lower()
            if len([field for field in self._fields if field[0].lower() == wanted]) >= most:
                raise ValueError(f"There may be at most {most} {name} headers in a message")
        self._fields.append(self.policy.header_store_parse(name, val))

    def __delitem__(self, name: str) -> None:
        wanted = name.lower()
        self._fields = [field for field in self._fields if field[0].lower() != wanted]

    def __contains__(self, name: str) -> bool:
        wanted = name.lower()
        return any([field[0].lower() == wanted for field in self._fields])

    def __iter__(self) -> Iterator[str]:
        for name, _ in self._fields:
            yield name

    def keys(self) -> list[str]:
        return [name for name, _ in self._fields]

    def values(self) -> list[Any]:
        return [self.policy.header_fetch_parse(name, value) for name, value in self._fields]

    def items(self) -> list[tuple[str, Any]]:
        return [(name, self.policy.header_fetch_parse(name, value)) for name, value in self._fields]

    def get(self, name: str, failobj: Any = None) -> Any:
        wanted = name.lower()
        for field, value in self._fields:
            if field.lower() == wanted:
                return self.policy.header_fetch_parse(field, value)
        return failobj

    def set_raw(self, name: str, value: Any) -> None:
        self._fields.append((name, value))

    def raw_items(self) -> Iterator[tuple[str, Any]]:
        return iter(self._fields.copy())

    def get_all(self, name: str, failobj: Any = None) -> Any:
        wanted = name.lower()
        found: list[Any] = []
        for field, value in self._fields:
            if field.lower() == wanted:
                found.append(self.policy.header_fetch_parse(field, value))
        return found if found else failobj

    def add_header(self, _name: str, _value: str | None, **_params: _Value | None) -> None:
        parts = [_shown_param(name.replace("_", "-"), value) for name, value in _params.items()]
        if _value is not None:
            parts.insert(0, _value)
        self[_name] = "; ".join(parts)

    def replace_header(self, _name: str, _value: Any) -> None:
        wanted = _name.lower()
        for at, (name, _) in enumerate(self._fields):
            if name.lower() == wanted:
                self._fields[at] = self.policy.header_store_parse(name, _value)
                return
        raise KeyError(_name)

    def get_content_type(self) -> str:
        value = self.get("content-type")
        if value is None:
            return self.get_default_type()
        kind = str(value).partition(";")[0].strip().lower()
        return kind if kind.count("/") == 1 else "text/plain"

    def get_content_maintype(self) -> str:
        return self.get_content_type().partition("/")[0]

    def get_content_subtype(self) -> str:
        return self.get_content_type().partition("/")[2]

    def get_default_type(self) -> str:
        return self._default_type

    def set_default_type(self, ctype: str) -> None:
        self._default_type = ctype

    # The parameters of a header with their quotes. The value itself is the first of them.
    def _all_params(self, header: str) -> list[tuple[str, _Value]] | None:
        value = self.get(header)
        return None if value is None else decode_params(_split_header(str(value)))

    def get_params(self, failobj: Any = None, header: str = "content-type", unquote: bool = True) -> Any:
        params = self._all_params(header)
        if params is None:
            return failobj
        return [(name, _without_quotes(value)) for name, value in params] if unquote else params

    def _param(self, param: str, header: str) -> _Value | None:
        wanted = param.lower()
        for name, value in self._all_params(header) or []:
            if name.lower() == wanted:
                return value
        return None

    def get_param(
        self, param: str, failobj: Any = None, header: str = "content-type", unquote: bool = True,
    ) -> Any:
        value = self._param(param, header)
        if value is None:
            return failobj
        return _without_quotes(value) if unquote else value

    def set_param(
        self, param: str, value: _Value | None, header: str = "Content-Type", requote: bool = True,
        charset: str | None = None, language: str = "", replace: bool = False,
    ) -> None:
        if charset and isinstance(value, str):
            value = charset, language, value
        added = _shown_param(param, value, requote)
        before = self.get(header)
        found = self._param(param, header)
        if found is None or found == "" or found == '""':
            text = str(before) if before is not None else "text/plain" if header.lower() == "content-type" else ""
            text = f"{text}; {added}" if text else added
        else:
            wanted = param.lower()
            parts: list[str] = []
            for name, old in self._all_params(header) or []:
                shown = _without_quotes(old) if requote else old
                parts.append(added if name.lower() == wanted else _shown_param(name, shown, requote))
            text = "; ".join(parts)
        if before is not None and text == str(before):
            return
        if replace:
            self.replace_header(header, text)
        else:
            del self[header]
            self[header] = text

    def del_param(self, param: str, header: str = "content-type", requote: bool = True) -> None:
        params = self._all_params(header)
        if params is None:
            return
        wanted = param.lower()
        parts: list[str] = []
        for name, value in params:
            if name.lower() != wanted:
                parts.append(_shown_param(name, _without_quotes(value) if requote else value, requote))
        text = "; ".join(parts)
        if text != str(self.get(header)):
            del self[header]
            self[header] = text

    def set_type(self, type: str, header: str = "Content-Type", requote: bool = True) -> None:
        if type.count("/") != 1:
            raise ValueError
        if header.lower() == "content-type":
            del self["mime-version"]
            self["MIME-Version"] = "1.0"
        params = self._all_params(header)
        if params is None:
            self[header] = type
            return
        del self[header]
        self[header] = type
        for name, value in params[1:]:
            self.set_param(name, _without_quotes(value) if requote else value, header, requote)

    def get_filename(self, failobj: Any = None) -> Any:
        name = self._param("filename", "content-disposition")
        if name is None:
            name = self._param("name", "content-type")
        return failobj if name is None else collapse_rfc2231_value(_without_quotes(name)).strip()

    def get_boundary(self, failobj: Any = None) -> Any:
        boundary = self._param("boundary", "content-type")
        return failobj if boundary is None else collapse_rfc2231_value(_without_quotes(boundary)).rstrip()

    def set_boundary(self, boundary: str) -> None:
        params = self._all_params("content-type")
        if params is None:
            raise HeaderParseError("No Content-Type header found")
        shown: list[str] = []
        is_there = False
        for name, value in params:
            if name.lower() == "boundary":
                name, value = "boundary", f'"{boundary}"'
                is_there = True
            shown.append(name if value == "" else f"{name}={value}")
        if not is_there:
            shown.append(f'boundary="{boundary}"')
        for at, (name, _) in enumerate(self._fields):
            if name.lower() == "content-type":
                self._fields[at] = self.policy.header_store_parse(name, "; ".join(shown))

    def get_content_charset(self, failobj: Any = None) -> Any:
        found = self._param("charset", "content-type")
        if found is None:
            return failobj
        value = _without_quotes(found)
        if isinstance(value, tuple):
            charset, _, text = value
            try:
                name = text.encode("raw-unicode-escape").decode(charset or "us-ascii")
            except (LookupError, UnicodeError):
                name = text
        else:
            name = value
        return name.lower() if name.isascii() else failobj

    def get_charsets(self, failobj: Any = None) -> list[Any]:
        return [part.get_content_charset(failobj) for part in self.walk()]

    def get_content_disposition(self) -> str | None:
        value = self.get("content-disposition")
        return None if value is None else str(value).partition(";")[0].strip().lower()

    def walk(self) -> Iterator[Message]:
        yield self
        parts = self._payload
        if isinstance(parts, list):
            for part in parts:
                yield from part.walk()

    # Another message with the same headers and the same body.
    def _twin(self) -> Message:
        twin = Message(self.policy)
        twin._fields = self._fields.copy()
        twin._payload = self._payload
        return twin

def _encode_7or8bit(message: Message) -> None:
    data = message._data()
    message["Content-Transfer-Encoding"] = "7bit" if data is None or data.isascii() else "8bit"

# An error is about one line.
def _as_bytes(text: str) -> bytes:
    try:
        return _from_raw(text)
    except UnicodeEncodeError:
        for line in text.split("\n"):
            _from_raw(line)
        raise

def _lines_of(text: str) -> list[str]:
    return text.replace("\r\n", "\n").replace("\r", "\n").split("\n")

def _with_marks(text: str) -> str:
    return ("\n" + text).replace("\nFrom ", "\n>From ")[1:]

# Whether a line ends without a space or a tab at the start of the next one.
def _has_open_end(text: str) -> bool:
    for at, c in enumerate(text):
        if c == "\n" or c == "\r":
            after = text[at + 1:at + 2]
            if after and after not in " \t" and not (c == "\r" and after == "\n"):
                return True
    return False

# Writes a message and everything within it. The bytes that a message for bytes can have are still
# characters in the text.
class _Writer:
    def __init__(self, policy: Policy | None, mangles: bool | None, length: int | None, is_binary: bool) -> None:
        self._own_policy = policy
        self._policy = policy or compat32
        self._is_mangled = (True if policy is None else policy.mangle_from_) if mangles is None else mangles
        self._most = length
        self._is_binary = is_binary
        self._end = "\n"

    # The text of a message, or of its headers before another body.
    def written(self, message: Message, unixfrom: bool, linesep: str | None, body: str | None = None) -> str:
        policy = self._own_policy or message.policy
        if linesep is not None or self._most is not None:
            policy = policy._twin()
            policy._take(-1 if self._most is None else self._most, linesep, None, None, None, None)
        before = message.policy, self._policy, self._end
        message.policy = policy
        self._policy = policy
        self._end = policy.linesep
        try:
            first = ""
            if unixfrom:
                first = (message.get_unixfrom() or f"From nobody {time.ctime(time.time())}") + self._end
            # The body comes first, because it can change the headers.
            headers = message
            if body is None:
                payload = message._payload
                if isinstance(payload, str) and _has_raw(payload) and self._needs_ascii(message, policy):
                    headers = self._with_charset(message)
                body = self._body(headers)
            text = first + self._headers(headers) + body
            RefuseLater(self._is_binary or not _has_raw(text), "bytes in the text of a message")
            return text
        finally:
            message.policy, self._policy, self._end = before

    def _needs_ascii(self, message: Message, policy: Policy) -> bool:
        is_text = message.get_content_maintype() not in ("multipart", "message")
        return is_text and (not self._is_binary or policy.cte_type == "7bit")

    # A message whose body says in its headers how it is written, if its character set is known.
    def _with_charset(self, message: Message) -> Message:
        charset = message.get_param("charset")
        payload = message._payload
        if charset is None or not isinstance(payload, str):
            return message
        body = message._twin()
        del body["content-transfer-encoding"]
        body.set_payload(payload, str(charset))
        twin = message._twin()
        twin._payload = body._payload
        for name in ("content-transfer-encoding", "content-type"):
            if name in twin:
                twin.replace_header(name, body[name])
            else:
                twin["Content-Transfer-Encoding"] = body[name]
        return twin

    def _headers(self, message: Message) -> str:
        policy = self._policy
        parts: list[str] = []
        for name, value in message._fields:
            folded = _with_raw(policy.fold_binary(name, value)) if self._is_binary else policy.fold(name, value)
            if policy.verify_generated_headers:
                shown = repr(_from_raw(folded)) if self._is_binary else repr(folded)
                if not folded.endswith(self._end):
                    end = repr(self._end.encode()) if self._is_binary else repr(self._end)
                    raise HeaderWriteError(f"folded header does not end with {end}: {shown}")
                if _has_open_end(folded.removesuffix(self._end)):
                    raise HeaderWriteError(f"folded header contains newline: {shown}")
            parts.append(folded)
        return "".join(parts) + self._end

    def _lines(self, text: str) -> str:
        if self._is_mangled:
            text = _with_marks(text)
        return self._end.join(_lines_of(text))

    def _body(self, message: Message) -> str:
        kind = message.get_content_type()
        main = kind.partition("/")[0]
        payload = message._payload
        if main == "multipart":
            return payload if isinstance(payload, str) else self._parts(message, kind, payload or [])
        if kind == "message/delivery-status" and isinstance(payload, list):
            texts = [self.written(part, False, self._end) for part in payload]
            return self._end.join([text.removesuffix(self._end) for text in texts])
        if main == "message":
            if isinstance(payload, list):
                return self.written(payload[0], False, self._end)
            if payload is None:
                raise TypeError("string argument expected, got 'NoneType'")
            return payload
        if isinstance(payload, list):
            raise TypeError("string payload expected: <class 'list'>")
        if payload is None:
            return ""
        return self._lines(payload if self._is_binary else message.get_payload())

    def _parts(self, message: Message, kind: str, parts: list[Message]) -> str:
        most = self._most
        if kind == "multipart/signed":
            # A signature is only right for headers as they are.
            self._most = 0
        texts = [self.written(part, False, self._end) for part in parts]
        self._most = most
        boundary = message.get_boundary()
        if not boundary:
            boundary = _made_boundary(self._end.join(texts))
            message.set_boundary(boundary)
        first = "" if message.preamble is None else self._lines(message.preamble) + self._end
        mark = f"--{boundary}"
        body = f"{self._end}{mark}{self._end}".join(texts)
        last = "" if message.epilogue is None else self._lines(message.epilogue)
        return f"{first}{mark}{self._end}{body}{self._end}{mark}--{self._end}{last}"

def _made_boundary(text: str) -> str:
    first = f"==============={random.randrange(9223372036854775807):019d}=="
    lines = set(text.split("\n"))
    boundary = first
    number = 0
    while f"--{boundary}" in lines or f"--{boundary}--" in lines:
        boundary = f"{first}.{number}"
        number += 1
    return boundary

class Generator:
    __module__ = "email.generator"

    def __init__(
        self, outfp: _TakesText, mangle_from_: bool | None = None, maxheaderlen: int | None = None, *,
        policy: Policy | None = None,
    ) -> None:
        self._file = outfp
        self._writer = _Writer(policy, mangle_from_, maxheaderlen, False)
        self.maxheaderlen = maxheaderlen
        self.policy = policy

    def write(self, s: str) -> None:
        self._file.write(s)

    def flatten(self, msg: Message, unixfrom: bool = False, linesep: str | None = None) -> None:
        self._file.write(self._writer.written(msg, unixfrom, linesep))

    def clone(self, fp: _TakesText) -> Generator:
        return Generator(fp, self._writer._is_mangled, None, policy=self.policy)

class BytesGenerator:
    __module__ = "email.generator"

    def __init__(
        self, outfp: _TakesBytes, mangle_from_: bool | None = None, maxheaderlen: int | None = None, *,
        policy: Policy | None = None,
    ) -> None:
        self._target = outfp
        self._writer = _Writer(policy, mangle_from_, maxheaderlen, True)
        self.maxheaderlen = maxheaderlen
        self.policy = policy

    def write(self, s: str) -> None:
        self._target.write(_from_raw(s))

    def flatten(self, msg: Message, unixfrom: bool = False, linesep: str | None = None) -> None:
        self._target.write(_as_bytes(self._writer.written(msg, unixfrom, linesep)))

    def clone(self, fp: _TakesBytes) -> BytesGenerator:
        return BytesGenerator(fp, self._writer._is_mangled, None, policy=self.policy)

class DecodedGenerator(Generator):
    __module__ = "email.generator"

    def __init__(
        self, outfp: _TakesText, mangle_from_: bool | None = None, maxheaderlen: int | None = None,
        fmt: str | None = None, *, policy: Policy | None = None,
    ) -> None:
        super().__init__(outfp, mangle_from_, maxheaderlen, policy=policy)
        self._format = "[Non-text (%(type)s) part of message omitted, filename %(filename)s]" if fmt is None else fmt

    def _remark(self, part: Message) -> str:
        first, *parts = self._format.split("%")
        found = [first]
        at = 0
        while at < len(parts):
            text = parts[at]
            at += 1
            if text == "" and at < len(parts):
                found.append("%" + parts[at])
                at += 1
                continue
            name, end, rest = text.removeprefix("(").partition(")s")
            RefuseLater(text.startswith("(") and end != "", "this format for the parts of a message")
            match name:
                case "type":
                    value = part.get_content_type()
                case "maintype":
                    value = part.get_content_maintype()
                case "subtype":
                    value = part.get_content_subtype()
                case "filename":
                    value = str(part.get_filename("[no filename]"))
                case "description":
                    value = str(part.get("Content-Description", "[no description]"))
                case "encoding":
                    value = str(part.get("Content-Transfer-Encoding", "[no encoding]"))
                case _:
                    raise KeyError(name)
            found.append(value + rest)
        return "".join(found)

    def flatten(self, msg: Message, unixfrom: bool = False, linesep: str | None = None) -> None:
        shown: list[str] = []
        for part in msg.walk():
            main = part.get_content_maintype()
            if main == "text":
                shown.append(f"{part.get_payload()}\n")
            elif main != "multipart":
                shown.append(f"{self._remark(part)}\n")
        self._file.write(self._writer.written(msg, unixfrom, linesep, "".join(shown)))
