# Later: DefragResultBytes ParseResultBytes SplitResultBytes urlparse(missing_as_none) urlsplit(missing_as_none) urldefrag(missing_as_none) urlunparse(keep_empty) urlunsplit(keep_empty) MAX_CACHE_SIZE unwrap
# Addresses of the web: their parts, and texts inside of them.
from ipaddress import IPv4Address, ip_address
from typing import Any, Callable, Iterable, Literal, Mapping, NamedTuple, Sequence

def RefuseLater(allowed: bool, text: str) -> None: ...

uses_relative = [
    "", "ftp", "http", "gopher", "nntp", "imap", "wais", "file", "https", "shttp", "mms", "prospero", "rtsp", "rtsps", "rtspu", "sftp",
    "svn", "svn+ssh", "ws", "wss",
]
uses_netloc = [
    "", "ftp", "http", "gopher", "nntp", "telnet", "imap", "wais", "file", "mms", "https", "shttp", "snews", "prospero", "rtsp", "rtsps",
    "rtspu", "rsync", "svn", "svn+ssh", "sftp", "nfs", "git", "git+ssh", "ws", "wss", "itms-services",
]
uses_params = [
    "", "ftp", "hdl", "prospero", "http", "imap", "https", "shttp", "rtsp", "rtsps", "rtspu", "sip", "sips", "mms", "sftp", "tel",
]
non_hierarchical = ["gopher", "hdl", "mailto", "news", "telnet", "wais", "imap", "snews", "sip", "sips"]
uses_query = ["", "http", "wais", "imap", "https", "shttp", "mms", "gopher", "rtsp", "rtsps", "rtspu", "sip", "sips"]
uses_fragment = [
    "", "ftp", "hdl", "http", "gopher", "news", "nntp", "wais", "https", "shttp", "snews", "file", "prospero",
]
scheme_chars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+-."

_KEPT = frozenset(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-~")
_CONTROLS = "".join([chr(code) for code in range(33)])
# Each of these becomes one of `/?#@:` when a host is normalized.
_CONFUSING = "\u2047\u2048\u2049\u2100\u2101\u2105\u2106\u2a74\ufe13\ufe16\ufe55\ufe56\ufe5f\ufe6b\uff03\uff0f\uff1a\uff1f\uff20"

def _user_of(netloc: str) -> str | None:
    user, has_user, _ = netloc.rpartition("@")
    return user.partition(":")[0] if has_user else None

def _password_of(netloc: str) -> str | None:
    _, has_password, password = netloc.rpartition("@")[0].partition(":")
    return password if has_password else None

def _host_and_port(netloc: str) -> tuple[str, str]:
    place = netloc.rpartition("@")[2]
    _, has_bracket, inside = place.partition("[")
    if has_bracket:
        host, _, rest = inside.partition("]")
        return host, rest.partition(":")[2]
    host, _, port = place.partition(":")
    return host, port

def _host_of(netloc: str) -> str | None:
    host, has_zone, zone = _host_and_port(netloc)[0].partition("%")
    host = host.lower() + has_zone + zone
    return host if host else None

def _port_of(netloc: str) -> int | None:
    port = _host_and_port(netloc)[1]
    if not port:
        return None
    if not (port.isdigit() and port.isascii()):
        raise ValueError(f"Port could not be cast to integer value as {port!r}")
    if int(port) > 65535:
        raise ValueError("Port out of range 0-65535")
    return int(port)

class DefragResult(NamedTuple):
    url: str
    fragment: str

    def geturl(self) -> str:
        return f"{self.url}#{self.fragment}" if self.fragment else self.url

class SplitResult(NamedTuple):
    scheme: str
    netloc: str
    path: str
    query: str
    fragment: str

    def geturl(self) -> str:
        return urlunsplit(self)

    @property
    def username(self) -> str | None:
        return _user_of(self.netloc)

    @property
    def password(self) -> str | None:
        return _password_of(self.netloc)

    @property
    def hostname(self) -> str | None:
        return _host_of(self.netloc)

    @property
    def port(self) -> int | None:
        return _port_of(self.netloc)

class ParseResult(NamedTuple):
    scheme: str
    netloc: str
    path: str
    params: str
    query: str
    fragment: str

    def geturl(self) -> str:
        return urlunparse(self)

    @property
    def username(self) -> str | None:
        return _user_of(self.netloc)

    @property
    def password(self) -> str | None:
        return _password_of(self.netloc)

    @property
    def hostname(self) -> str | None:
        return _host_of(self.netloc)

    @property
    def port(self) -> int | None:
        return _port_of(self.netloc)

def _check_netloc(netloc: str) -> None:
    if ("[" in netloc) != ("]" in netloc):
        raise ValueError("Invalid IPv6 URL")
    if "[" in netloc:
        place = netloc.rpartition("@")[2]
        before, has_bracket, inside = place.partition("[")
        host, _, rest = inside.partition("]") if has_bracket else place.partition(":")
        if has_bracket and (before or rest and rest[0] != ":"):
            raise ValueError("Invalid IPv6 URL")
        if host.startswith("v"):
            version, _, address = host[1:].partition(".")
            if not version or version.strip("0123456789abcdefABCDEF") or not address or "\n" in address:
                raise ValueError("IPvFuture address is invalid")
        elif isinstance(ip_address(host), IPv4Address):
            raise ValueError("An IPv4 address cannot be in brackets")
    if not netloc.isascii():
        for character in netloc:
            if character in _CONFUSING:
                raise ValueError(f"netloc '{netloc}' contains invalid characters under NFKC normalization")

def _scheme_size(url: str) -> int:
    size = url.find(":")
    if size < 1 or not (url[0].isascii() and url[0].isalpha()) or url[:size].strip(scheme_chars):
        return 0
    return size

# The parts of an address. `None` stands for one that isn't there, which is not the same as an empty one.
def _split(url: str, scheme: str, allow_fragments: bool) -> tuple[str, str | None, str, str | None, str | None]:
    url = url.lstrip(_CONTROLS)
    scheme = scheme.strip(_CONTROLS)
    for unsafe in "\t\r\n":
        url = url.replace(unsafe, "")
        scheme = scheme.replace(unsafe, "")
    size = _scheme_size(url)
    if size:
        scheme, url = url[:size].lower(), url[size + 1:]
    netloc: str | None = None
    if url.startswith("//"):
        ends = [end for end in (url.find(mark, 2) for mark in "/?#") if end >= 0]
        end = min(ends) if ends else len(url)
        netloc, url = url[2:end], url[end:]
        _check_netloc(netloc)
    fragment: str | None = None
    query: str | None = None
    if allow_fragments and "#" in url:
        url, _, fragment = url.partition("#")
    if "?" in url:
        url, _, query = url.partition("?")
    return scheme, netloc, url, query, fragment

def _params_of(scheme: str, path: str) -> tuple[str, str | None]:
    if scheme in uses_params and ";" in path:
        at = path.find(";", path.rfind("/") + 1)
        if at >= 0:
            return path[:at], path[at + 1:]
    return path, None

def urlsplit(url: str, scheme: str | None = None, allow_fragments: bool = True) -> SplitResult:
    scheme, netloc, path, query, fragment = _split(url, scheme or "", allow_fragments)
    return SplitResult(scheme, netloc or "", path, query or "", fragment or "")

def urlparse(url: str, scheme: str | None = None, allow_fragments: bool = True) -> ParseResult:
    scheme, netloc, path, query, fragment = _split(url, scheme or "", allow_fragments)
    path, params = _params_of(scheme, path)
    return ParseResult(scheme, netloc or "", path, params or "", query or "", fragment or "")

def _joined(scheme: str, netloc: str | None, path: str, query: str | None, fragment: str | None) -> str:
    if netloc is not None:
        path = f"//{netloc}{'/' if path and path[0] != '/' else ''}{path}"
    elif path.startswith("//"):
        path = "//" + path
    if scheme:
        path = f"{scheme}:{path}"
    if query is not None:
        path = f"{path}?{query}"
    return path if fragment is None else f"{path}#{fragment}"

# An empty place only counts where one is usual.
def _netloc_for(scheme: str, netloc: str, path: str) -> str | None:
    if netloc or scheme and scheme in uses_netloc and path[:1] in ("", "/"):
        return netloc
    return None

def urlunsplit(components: Iterable[str]) -> str:
    scheme, netloc, path, query, fragment = components
    return _joined(scheme, _netloc_for(scheme, netloc, path), path, query or None, fragment or None)

def urlunparse(components: Iterable[str]) -> str:
    scheme, netloc, path, params, query, fragment = components
    place = _netloc_for(scheme, netloc, path)
    return _joined(scheme, place, f"{path};{params}" if params else path, query or None, fragment or None)

def urldefrag(url: str) -> DefragResult:
    if "#" not in url:
        return DefragResult(url, "")
    scheme, netloc, path, query, fragment = _split(url, "", True)
    return DefragResult(_joined(scheme, netloc, path, query, None), fragment or "")

def urljoin(base: str, url: str, allow_fragments: bool = True) -> str:
    if not base:
        return url
    if not url:
        return base
    old_scheme, old_netloc, old_path, old_query, old_fragment = _split(base, "", allow_fragments)
    scheme, netloc, path, query, fragment = _split(url, old_scheme, allow_fragments)
    if scheme != old_scheme or scheme not in uses_relative:
        return url
    if scheme in uses_netloc:
        if netloc:
            return _joined(scheme, netloc, path, query, fragment)
        netloc = old_netloc
    if not path:
        if query is None:
            query, fragment = old_query, old_fragment if fragment is None else fragment
        return _joined(scheme, netloc, old_path, query, fragment)
    steps = path.split("/")
    if path[:1] != "/":
        before = old_path.split("/")
        steps = (before[:-1] if before[-1] else before) + steps
        # Empty steps only count at both ends.
        steps[1:-1] = [step for step in steps[1:-1] if step]
    kept: list[str] = []
    for step in steps:
        if step == "..":
            if kept:
                kept.pop()
        elif step != ".":
            kept.append(step)
    if steps[-1] in (".", ".."):
        kept.append("")
    return _joined(scheme, netloc, "/".join(kept) or "/", query, fragment)

def quote(string: str | bytes, safe: str = "/", encoding: str | None = None, errors: str | None = None) -> str:
    if isinstance(string, bytes):
        if encoding is not None:
            raise TypeError("quote() doesn't support 'encoding' for bytes")
        if errors is not None:
            raise TypeError("quote() doesn't support 'errors' for bytes")
        return quote_from_bytes(string, safe)
    if not string:
        return string
    return quote_from_bytes(string.encode(encoding or "utf-8", errors or "strict"), safe)

def quote_plus(string: str | bytes, safe: str = "", encoding: str | None = None, errors: str | None = None) -> str:
    if isinstance(string, str) and " " not in string or isinstance(string, bytes) and b" " not in string:
        return quote(string, safe, encoding, errors)
    return quote(string, safe + " ", encoding, errors).replace(" ", "+")

def quote_from_bytes(bs: bytes, safe: str = "/") -> str:
    kept = _KEPT | frozenset(safe.encode("ascii", "ignore"))
    return "".join([chr(byte) if byte in kept else f"%{byte:02X}" for byte in bs])

def _hex(digit: int) -> int:
    if 48 <= digit <= 57:
        return digit - 48
    if 65 <= digit <= 70:
        return digit - 55
    return digit - 87 if 97 <= digit <= 102 else -1

def unquote_to_bytes(string: str | bytes) -> bytes:
    data = string.encode("utf-8") if isinstance(string, str) else string
    if b"%" not in data:
        return data
    result = bytearray()
    at = 0
    while at < len(data):
        if data[at] == 37 and at + 2 < len(data) and _hex(data[at + 1]) >= 0 and _hex(data[at + 2]) >= 0:
            result.append(_hex(data[at + 1]) * 16 + _hex(data[at + 2]))
            at += 3
        else:
            result.append(data[at])
            at += 1
    return bytes(result)

def unquote(string: str | bytes, encoding: str = "utf-8", errors: str = "replace") -> str:
    if isinstance(string, bytes):
        return unquote_to_bytes(string).decode(encoding, errors)
    if "%" not in string:
        return string
    if string.isascii():
        return unquote_to_bytes(string).decode(encoding, errors)
    # Every row of simple characters stands for itself.
    parts: list[str] = []
    start = 0
    for at, character in enumerate(string):
        if not character.isascii():
            parts += [unquote_to_bytes(string[start:at]).decode(encoding, errors), character]
            start = at + 1
    parts.append(unquote_to_bytes(string[start:]).decode(encoding, errors))
    return "".join(parts)

def unquote_plus(string: str, encoding: str = "utf-8", errors: str = "replace") -> str:
    return unquote(string.replace("+", " "), encoding, errors)

def parse_qsl(
    qs: str, keep_blank_values: bool = False, strict_parsing: bool = False, encoding: str = "utf-8", errors: str = "replace",
    max_num_fields: int | None = None, separator: str = "&",
) -> list[tuple[str, str]]:
    if not separator:
        raise ValueError("Separator must be of type string or bytes.")
    found: list[tuple[str, str]] = []
    if not qs:
        return found
    if max_num_fields is not None and max_num_fields < 1 + qs.count(separator):
        raise ValueError("Max number of fields exceeded")
    for field in qs.split(separator):
        name, has_value, value = field.partition("=")
        if strict_parsing and not has_value:
            raise ValueError(f"bad query field: {field!r}")
        if value or field and keep_blank_values:
            found.append((unquote_plus(name, encoding, errors), unquote_plus(value, encoding, errors)))
    return found

def parse_qs(
    qs: str, keep_blank_values: bool = False, strict_parsing: bool = False, encoding: str = "utf-8", errors: str = "replace",
    max_num_fields: int | None = None, separator: str = "&",
) -> dict[str, list[str]]:
    found: dict[str, list[str]] = {}
    for name, value in parse_qsl(qs, keep_blank_values, strict_parsing, encoding, errors, max_num_fields, separator):
        found.setdefault(name, []).append(value)
    return found

type _Quote = Callable[[str | bytes, str, str | None, str | None], str]

def _quoted(value: Any, how: _Quote, safe: str, encoding: str | None, errors: str | None) -> str:
    if isinstance(value, bytes):
        return how(value, safe, None, None)
    return how(str(value), safe, encoding, errors)

def _encoded(
    pairs: list[tuple[Any, Any]], doseq: bool, safe: str, encoding: str | None, errors: str | None, how: _Quote
) -> str:
    parts: list[str] = []
    for key, value in pairs:
        name = _quoted(key, how, safe, encoding, errors)
        if doseq and isinstance(value, (list, tuple, dict, set)):
            parts += [f"{name}={_quoted(item, how, safe, encoding, errors)}" for item in value]
        else:
            parts.append(f"{name}={_quoted(value, how, safe, encoding, errors)}")
    return "&".join(parts)

def urlencode[K](
    query: Mapping[K, Any], doseq: bool = False, safe: str = "", encoding: str | None = None, errors: str | None = None,
    quote_via: _Quote = quote_plus,
) -> str:
    pairs: list[tuple[Any, Any]] = [(key, value) for key, value in query.items()]
    return _encoded(pairs, doseq, safe, encoding, errors, quote_via)

def urlencode[K, V](
    query: Sequence[tuple[K, V]], doseq: bool = False, safe: str = "", encoding: str | None = None, errors: str | None = None,
    quote_via: _Quote = quote_plus,
) -> str:
    pairs: list[tuple[Any, Any]] = [(key, value) for key, value in query]
    return _encoded(pairs, doseq, safe, encoding, errors, quote_via)
