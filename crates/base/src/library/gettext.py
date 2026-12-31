# Messages in the language of the user, from the `.mo` files of a program.
import copy
import os
import struct
from builtins.bytes import _bytes_decode
from builtins.languages import normalize
from io import BufferedReader, open
from typing import Callable, Iterable, Literal, Protocol

def SysPlatform() -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

class _Source(Protocol):
    def read(self, size: int = -1, /) -> bytes: ...

_CONTEXT = "\x04"

# What is found for a number, and how many brackets Python would put around it.
class _Form:
    def __init__(self, compute: Callable[[int], int], depth: int, is_comparison: bool = False) -> None:
        self._compute = compute
        self._depth = depth
        self._is_comparison = is_comparison

    # As a part of a comparison.
    def _in_brackets(self) -> _Form:
        return _Form(self._compute, self._depth + self._is_comparison)

_RANKS = {"||": 1, "&&": 2, "==": 3, "!=": 3, "<": 4, ">": 4, "<=": 4, ">=": 4, "+": 5, "-": 5, "*": 6, "/": 6, "%": 6}

# Reads the expression in C that says which form of a message a number needs.
class _FormReader:
    def __init__(self, text: str) -> None:
        self._text = text
        self._at = 0
        self._part = ""

    def _step(self) -> str:
        text = self._text
        while text[self._at:self._at + 1] in (" ", "\t"):
            self._at += 1
        start = self._at
        end = start + 1
        letter = text[start:end]
        if letter == "_" or letter.isalnum():
            while text[end:end + 1] == "_" or text[end:end + 1].isalnum():
                end += 1
            is_known = text[start:end] == "n" or text[start:end].isdecimal() and text[start:end].isascii()
        else:
            if text[start:end + 1] in ("==", "!=", "<=", ">=", "&&", "||"):
                end += 1
            is_known = end > start + 1 or letter in "-*/%+?:<>!()"
        if not is_known:
            raise ValueError(f"invalid token in plural form: {text[start:end]}")
        self._part = text[start:end]
        self._at = min(end, len(text))
        return self._part

    def _refuse(self) -> ValueError:
        if self._part:
            return ValueError(f"unexpected token in plural form: {self._part}")
        return ValueError("unexpected end of plural form")

    def _single(self) -> _Form:
        match self._part:
            case "!":
                self._step()
                inner = self._single()
                compute = inner._compute
                return _Form(lambda n: int(not compute(n)), inner._depth)
            case "(":
                self._step()
                inner = self._choice(False)
                if self._part != ")":
                    raise ValueError("unbalanced parenthesis in plural form")
                self._step()
                return _Form(inner._compute, inner._depth + 1)
            case "n":
                self._step()
                return _Form(lambda n: n, 0)
        if not self._part.isdecimal():
            raise self._refuse()
        number = int(self._part)
        self._step()
        return _Form(lambda n: number, 0)

    def _operation(self, rank: int) -> _Form:
        left = self._single()
        while _RANKS.get(self._part, 0) >= rank:
            sign = self._part
            self._step()
            right = self._operation(_RANKS[sign] + 1)
            is_comparison = _RANKS[sign] in (3, 4)
            if is_comparison:
                left, right = left._in_brackets(), right._in_brackets()
            compute = _joined(sign, left._compute, right._compute)
            left = _Form(compute, max(left._depth, right._depth), is_comparison)
        return left

    def _choice(self, is_inside: bool) -> _Form:
        test = self._operation(1)
        if self._part != "?":
            return test
        self._step()
        first = self._choice(True)
        if self._part != ":":
            raise self._refuse()
        self._step()
        second = self._choice(False)
        compute, one, other = test._compute, first._compute, second._compute
        depth = max(test._depth, first._depth, second._depth) + is_inside
        return _Form(lambda n: one(n) if compute(n) else other(n), depth)

def _joined(sign: str, left: Callable[[int], int], right: Callable[[int], int]) -> Callable[[int], int]:
    match sign:
        case "||":
            return lambda n: left(n) or right(n)
        case "&&":
            return lambda n: left(n) and right(n)
        case "==":
            return lambda n: int(left(n) == right(n))
        case "!=":
            return lambda n: int(left(n) != right(n))
        case "<":
            return lambda n: int(left(n) < right(n))
        case ">":
            return lambda n: int(left(n) > right(n))
        case "<=":
            return lambda n: int(left(n) <= right(n))
        case ">=":
            return lambda n: int(left(n) >= right(n))
        case "+":
            return lambda n: left(n) + right(n)
        case "-":
            return lambda n: left(n) - right(n)
        case "*":
            return lambda n: left(n) * right(n)
        case "/":
            return lambda n: left(n) // right(n)
    return lambda n: left(n) % right(n)

def c2py(plural: str) -> Callable[[int], int]:
    if len(plural) > 1000:
        raise ValueError("plural form expression is too long")
    reader = _FormReader(plural)
    reader._step()
    form = reader._choice(False)
    if reader._part:
        raise reader._refuse()
    if form._depth > 20:
        raise ValueError("plural form expression is too complex")
    return form._compute

class NullTranslations:
    def __init__(self, fp: _Source | None = None) -> None:
        self._info: dict[str, str] = {}
        self._charset: str | None = None
        self._fallback: NullTranslations | None = None
        if fp is not None:
            self._parse(fp)

    def _parse(self, fp: _Source) -> None:
        pass

    def add_fallback(self, fallback: NullTranslations) -> None:
        if self._fallback is not None:
            self._fallback.add_fallback(fallback)
        else:
            self._fallback = fallback

    def gettext(self, message: str) -> str:
        return message if self._fallback is None else self._fallback.gettext(message)

    def ngettext(self, msgid1: str, msgid2: str, n: int) -> str:
        if self._fallback is not None:
            return self._fallback.ngettext(msgid1, msgid2, n)
        return msgid1 if n == 1 else msgid2

    def pgettext(self, context: str, message: str) -> str:
        return message if self._fallback is None else self._fallback.pgettext(context, message)

    def npgettext(self, context: str, msgid1: str, msgid2: str, n: int) -> str:
        if self._fallback is not None:
            return self._fallback.npgettext(context, msgid1, msgid2, n)
        return msgid1 if n == 1 else msgid2

    def info(self) -> dict[str, str]:
        return self._info

    def charset(self) -> str | None:
        return self._charset

    def install(self, names: Iterable[str] | None = None) -> None:
        global _installed
        RefuseLater(names is None or not list(names), "`names` in `install` of `gettext` is not supported yet")
        _installed = self

_installed: NullTranslations | None = None

# What `_("text")` calls after `install`.
def _installed_text(message: str, /) -> str:
    if _installed is None:
        raise NameError("name '_' is not defined")
    return _installed.gettext(message)

# So many whole numbers of four bytes.
def _numbers(data: bytes, at: int, count: int, order: Literal["little", "big"]) -> list[int]:
    if len(data) < at + 4 * count:
        raise struct.error(f"unpack requires a buffer of {4 * count} bytes")
    return [int.from_bytes(data[at + 4 * place:at + 4 * place + 4], order) for place in range(count)]

# `OSError(0, text, name)`
def _bad_file(text: str, name: str) -> OSError:
    error = OSError(f"[Errno 0] {text}: {name!r}")
    error._args = f"0, {text!r}"
    return error

class GNUTranslations(NullTranslations):
    LE_MAGIC = 0x950412DE
    BE_MAGIC = 0xDE120495
    CONTEXT = "%s\x04%s"
    VERSIONS = (0, 1)

    def __init__(self, fp: _Source | None = None) -> None:
        self._texts: dict[str, str] = {}
        self._forms: dict[tuple[str, int], str] = {}
        self.plural: Callable[[int], int] = lambda n: int(n != 1)
        super().__init__(fp)

    def _parse(self, fp: _Source) -> None:
        name = str(fp.name) if isinstance(fp, BufferedReader) else ""
        data = fp.read()
        order: Literal["little", "big"] = "little"
        magic = _numbers(data, 0, 1, order)[0]
        if magic != self.LE_MAGIC:
            order = "big"
            if _numbers(data, 0, 1, order)[0] != self.LE_MAGIC:
                raise _bad_file("Bad magic number", name)
        version, count, ids, texts = _numbers(data, 4, 4, order)
        if version >> 16 not in self.VERSIONS:
            raise _bad_file(f"Bad version number {version >> 16}", name)
        for place in range(count):
            size, start = _numbers(data, ids + 8 * place, 2, order)
            text_size, text_start = _numbers(data, texts + 8 * place, 2, order)
            if start + size >= len(data) or text_start + text_size >= len(data):
                raise _bad_file("File is corrupt", name)
            message, text = data[start:start + size], data[text_start:text_start + text_size]
            if not message:
                self._describe(text.decode())
            charset = self._charset or "ascii"
            if b"\0" in message:
                message, _ = message.split(b"\0")
                key = message.decode(charset)
                for number, form in enumerate(text.split(b"\0")):
                    self._forms[key, number] = form.decode(charset)
            else:
                self._texts[message.decode(charset)] = text.decode(charset)

    # Reads the lines about the messages, which are the text for an empty one.
    def _describe(self, text: str) -> None:
        last = ""
        for line in text.split("\n"):
            line = line.strip()
            if not line or line.startswith("#-#-#-#-#") and line.endswith("#-#-#-#-#"):
                continue
            name, colon, value = line.partition(":")
            if not colon:
                if last:
                    self._info[last] += "\n" + line
                continue
            last = name.strip().lower()
            value = value.strip()
            self._info[last] = value
            if last == "content-type":
                self._charset = value.split("charset=")[1]
            elif last == "plural-forms":
                self.plural = c2py(value.split(";")[1].split("plural=")[1])

    def _found(self, message: str) -> str | None:
        found = self._texts.get(message)
        return self._forms.get((message, self.plural(1))) if found is None else found

    def gettext(self, message: str) -> str:
        found = self._found(message)
        return super().gettext(message) if found is None else found

    def ngettext(self, msgid1: str, msgid2: str, n: int) -> str:
        found = self._forms.get((msgid1, self.plural(n)))
        return super().ngettext(msgid1, msgid2, n) if found is None else found

    def pgettext(self, context: str, message: str) -> str:
        found = self._found(context + _CONTEXT + message)
        return super().pgettext(context, message) if found is None else found

    def npgettext(self, context: str, msgid1: str, msgid2: str, n: int) -> str:
        found = self._forms.get((context + _CONTEXT + msgid1, self.plural(n)))
        return super().npgettext(context, msgid1, msgid2, n) if found is None else found

# The names for a language, from the most exact one to the shortest.
def _names_of(language: str) -> list[str]:
    name, sign, modifier = normalize(language).partition("@")
    name, point, encoding = name.partition(".")
    name, line, country = name.partition("_")
    found: list[str] = []
    for has_modifier in (True, False)[not sign:]:
        for has_country in (True, False)[not line:]:
            for has_encoding in (True, False)[not point:]:
                found.append(name + (line + country) * has_country + (point + encoding) * has_encoding
                             + (sign + modifier) * has_modifier)
    return found

def _wanted_languages() -> list[str]:
    for name in ("LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"):
        if os.environ.get(name):
            return os.environ[name].split(":")
    return []

def _files_of(domain: str, localedir: str | None, languages: Iterable[str] | None) -> list[str]:
    wanted = _wanted_languages() if languages is None else list(languages)
    names: list[str] = []
    for language in [*wanted, *([] if "C" in wanted or languages is not None else ["C"])]:
        for name in _names_of(language):
            if name not in names:
                names.append(name)
    found: list[str] = []
    for name in names:
        if name == "C":
            break
        path = os.path.join(localedir or _default_localedir, name, "LC_MESSAGES", f"{domain}.mo")
        if os.path.exists(path):
            found.append(path)
    return found

def find(
    domain: str, localedir: str | None = None, languages: Iterable[str] | None = None, all: Literal[False] = False,
) -> str | None:
    found = _files_of(domain, localedir, languages)
    return found[0] if found else None

def find(domain: str, localedir: str | None, languages: Iterable[str] | None, all: Literal[True]) -> list[str]:
    return _files_of(domain, localedir, languages)

def find(
    domain: str, localedir: str | None = None, languages: Iterable[str] | None = None, *, all: Literal[True],
) -> list[str]:
    return _files_of(domain, localedir, languages)

_default_localedir = "/usr/share/locale"
_read: dict[str, GNUTranslations] = {}

def translation(
    domain: str, localedir: str | None = None, languages: Iterable[str] | None = None,
    class_: Callable[[BufferedReader], NullTranslations] | None = None, fallback: bool = False,
) -> NullTranslations:
    all: list[NullTranslations] = []
    for path in _files_of(domain, localedir, languages):
        path = os.path.abspath(path)
        if class_ is None and path in _read:
            all.append(copy.copy(_read[path]))
            continue
        with open(path, "rb") as file:
            if class_ is None:
                _read[path] = GNUTranslations(file)
                all.append(copy.copy(_read[path]))
            else:
                all.append(class_(file))
    if not all:
        if not fallback:
            raise FileNotFoundError(2, "No translation file found for domain", domain)
        return NullTranslations()
    for other in all[1:]:
        all[0].add_fallback(other)
    return all[0]

def Catalog(
    domain: str, localedir: str | None = None, languages: Iterable[str] | None = None,
    class_: Callable[[BufferedReader], NullTranslations] | None = None, fallback: bool = False,
) -> NullTranslations:
    return translation(domain, localedir, languages, class_, fallback)

def install(domain: str, localedir: str | None = None, *, names: Iterable[str] | None = None) -> None:
    translation(domain, localedir, fallback=True).install(names)

_domain = "messages"
_folders: dict[str, str] = {}

def textdomain(domain: str | None = None) -> str:
    global _domain
    if domain is not None:
        _domain = domain
    return _domain

def bindtextdomain(domain: str, localedir: str | None = None) -> str:
    if localedir is not None:
        _folders[domain] = localedir
    return _folders.get(domain, _default_localedir)

# Without a file, each message stands for itself.
def _messages(domain: str) -> NullTranslations:
    return translation(domain, _folders.get(domain), fallback=True)

def gettext(message: str) -> str:
    return _messages(_domain).gettext(message)

def ngettext(msgid1: str, msgid2: str, n: int) -> str:
    return _messages(_domain).ngettext(msgid1, msgid2, n)

def pgettext(context: str, message: str) -> str:
    return _messages(_domain).pgettext(context, message)

def npgettext(context: str, msgid1: str, msgid2: str, n: int) -> str:
    return _messages(_domain).npgettext(context, msgid1, msgid2, n)

def dgettext(domain: str, message: str) -> str:
    return _messages(domain).gettext(message)

def dngettext(domain: str, msgid1: str, msgid2: str, n: int) -> str:
    return _messages(domain).ngettext(msgid1, msgid2, n)

def dpgettext(domain: str, context: str, message: str) -> str:
    return _messages(domain).pgettext(context, message)

def dnpgettext(domain: str, context: str, msgid1: str, msgid2: str, n: int) -> str:
    return _messages(domain).npgettext(context, msgid1, msgid2, n)
