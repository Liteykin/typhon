# How the text of a message in a certain character set is written, in headers and in the body.
from builtins.functions import _Iterator
from codecs import _name_of
from email.base64mime import body_encode as _base64_body, header_encode as _base64_word, header_length as _base64_length
from email.errors import CharsetError
from email.quoprimime import body_encode as _quoted_body, header_encode as _quoted_word, header_length as _quoted_length

def CodecNumber(name: str) -> int: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

QP = 1
BASE64 = 2
SHORTEST = 3
RFC2047_CHROME_LEN = 7
DEFAULT_CHARSET = "us-ascii"
UNKNOWN8BIT = "unknown-8bit"

# For each of them, how to write it in headers and in the body, and what it is converted to.
CHARSETS: dict[str, tuple[int | None, int | None, str | None]] = {
    "iso-8859-1": (1, 1, None), "iso-8859-2": (1, 1, None), "iso-8859-3": (1, 1, None), "iso-8859-4": (1, 1, None),
    "iso-8859-9": (1, 1, None), "iso-8859-10": (1, 1, None), "iso-8859-13": (1, 1, None), "iso-8859-14": (1, 1, None),
    "iso-8859-15": (1, 1, None), "iso-8859-16": (1, 1, None), "windows-1252": (1, 1, None), "viscii": (1, 1, None),
    "us-ascii": (None, None, None), "big5": (2, 2, None), "gb2312": (2, 2, None), "euc-jp": (2, None, "iso-2022-jp"),
    "shift_jis": (2, None, "iso-2022-jp"), "iso-2022-jp": (2, None, None), "koi8-r": (2, 2, None),
}
ALIASES: dict[str, str] = {
    "ascii": "us-ascii", "big5hkscs": "big5-hkscs", "cp037": "ibm037", "cp1026": "ibm1026", "cp1140": "ibm01140",
    "cp1250": "windows-1250", "cp1251": "windows-1251", "cp1252": "windows-1252", "cp1253": "windows-1253",
    "cp1254": "windows-1254", "cp1255": "windows-1255", "cp1256": "windows-1256", "cp1257": "windows-1257",
    "cp1258": "windows-1258", "cp273": "ibm273", "cp424": "ibm424", "cp437": "ibm437", "cp500": "ibm500",
    "cp775": "ibm775", "cp850": "ibm850", "cp852": "ibm852", "cp855": "ibm855", "cp857": "ibm857",
    "cp858": "ibm00858", "cp860": "ibm860", "cp861": "ibm861", "cp862": "ibm862", "cp863": "ibm863",
    "cp864": "ibm864", "cp865": "ibm865", "cp866": "ibm866", "cp869": "ibm869", "cp874": "windows-874",
    "euc_jp": "euc-jp", "euc_kr": "euc-kr", "hz": "hz-gb-2312", "iso2022_jp": "iso-2022-jp",
    "iso2022_jp_2": "iso-2022-jp-2", "iso2022_kr": "iso-2022-kr", "iso8859-1": "iso-8859-1",
    "iso8859-10": "iso-8859-10", "iso8859-11": "iso-8859-11", "iso8859-13": "iso-8859-13",
    "iso8859-14": "iso-8859-14", "iso8859-15": "iso-8859-15", "iso8859-16": "iso-8859-16", "iso8859-2": "iso-8859-2",
    "iso8859-3": "iso-8859-3", "iso8859-4": "iso-8859-4", "iso8859-5": "iso-8859-5", "iso8859-6": "iso-8859-6",
    "iso8859-7": "iso-8859-7", "iso8859-8": "iso-8859-8-i", "iso8859-9": "iso-8859-9", "kz1048": "kz-1048",
    "mac-roman": "macintosh", "cp949": "ks_c_5601-1987",
}
CODEC_MAP: dict[str, str | None] = {"us-ascii": None}

# Bytes that no known character set explains are characters at the very end of all of them, so
# that they can go through a text and come back.
_RAW = 0x10FF00

def _with_raw(data: bytes) -> str:
    if data.isascii():
        return data.decode("ascii")
    return "".join([chr(_RAW + number) if number > 127 else chr(number) for number in data])

# The byte that a character stands for, or a negative number.
def _raw_number(c: str) -> int:
    return ord(c) - _RAW if ord(c) >= _RAW + 128 else -1

def _has_raw(text: str) -> bool:
    return not text.isascii() and any([ord(c) >= _RAW + 128 for c in text])

# The bytes of a text that has nothing but ASCII apart from them.
def _from_raw(text: str) -> bytes:
    if text.isascii():
        return text.encode("ascii")
    parts = [ord(c) - _RAW if ord(c) >= _RAW else ord(c) for c in text]
    for at, number in enumerate(parts):
        if number > 255 or number > 127 and ord(text[at]) < _RAW:
            text.encode("ascii")
    return bytes(parts)

def _encoded(text: str, codec: str | None) -> bytes:
    return _from_raw(text) if codec == UNKNOWN8BIT else text.encode(codec or "us-ascii")

def add_charset(
    charset: str, header_enc: int | None = None, body_enc: int | None = None, output_charset: str | None = None,
) -> None:
    if body_enc == SHORTEST:
        raise ValueError("SHORTEST not allowed for body_enc")
    CHARSETS[charset] = (header_enc, body_enc, output_charset)

def add_alias(alias: str, canonical: str) -> None:
    ALIASES[alias] = canonical

def add_codec(charset: str, codecname: str) -> None:
    CODEC_MAP[charset] = codecname

class Charset:
    __module__ = "email.charset"

    def __init__(self, input_charset: str | bytes = DEFAULT_CHARSET) -> None:
        if not input_charset.isascii():
            raise CharsetError(input_charset)
        name = input_charset if isinstance(input_charset, str) else input_charset.decode("ascii")
        name = name.lower()
        if name not in CHARSETS and name not in ALIASES and CodecNumber(name) >= 0:
            name = _name_of(name)
        self.input_charset = ALIASES.get(name, name)
        header, body, other = CHARSETS.get(self.input_charset, (SHORTEST, BASE64, None))
        self.header_encoding = header
        self.body_encoding = body
        other = other or self.input_charset
        self.output_charset: str | None = ALIASES.get(other, other)
        self.input_codec = CODEC_MAP.get(self.input_charset, self.input_charset)
        self.output_codec = CODEC_MAP.get(ALIASES.get(other, other), ALIASES.get(other, other))

    def __repr__(self) -> str:
        return self.input_charset.lower()

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Charset):
            return self.input_charset.lower() == other.input_charset.lower()
        return isinstance(other, str) and self.input_charset.lower() == other.lower()

    # The name of the coding of the body, or nothing if the text says it.
    def _body_coding(self) -> str:
        if self.body_encoding == SHORTEST:
            raise AssertionError
        return "quoted-printable" if self.body_encoding == QP else "base64" if self.body_encoding == BASE64 else ""

    def get_body_encoding(self) -> str:
        coding = self._body_coding()
        RefuseLater(coding != "", "the function that finds the coding for a character set")
        return coding

    def get_output_charset(self) -> str:
        return self.output_charset or self.input_charset

    # Whether a header gets base64, or none if it stays as it is.
    def _wants_base64(self, data: bytes) -> bool | None:
        how = self.header_encoding
        if how == SHORTEST:
            return _base64_length(data) < _quoted_length(data)
        return how == BASE64 if how in (QP, BASE64) else None

    def _word(self, text: str, is_base64: bool) -> str:
        codec = self.output_codec or "us-ascii"
        data = _encoded(text, codec)
        return _base64_word(data, codec) if is_base64 else _quoted_word(data, codec)

    def header_encode(self, string: str) -> str:
        is_base64 = self._wants_base64(_encoded(string, self.output_codec))
        return string if is_base64 is None else self._word(string, is_base64)

    # Encoded words, the first of which has less space than the others. There is none for the
    # first line if nothing fits there.
    def header_encode_lines(self, string: str, maxlengths: _Iterator[int]) -> list[str | None]:
        is_base64 = self._wants_base64(_encoded(string, self.output_codec))
        if is_base64 is None:
            raise AttributeError("'NoneType' object has no attribute 'header_encode'")
        charset = self.get_output_charset()
        chrome = len(charset) + RFC2047_CHROME_LEN
        lines: list[str | None] = []
        room = next(maxlengths) - chrome
        start = 0
        for at in range(len(string)):
            data = _encoded(string[start:at + 1], charset)
            size = _base64_length(data) if is_base64 else _quoted_length(data)
            if size > room:
                lines.append(self._word(string[start:at], is_base64) if lines or at > start else None)
                start = at
                room = next(maxlengths) - chrome
        lines.append(self._word(string[start:], is_base64))
        return lines

    def body_encode(self, string: str) -> str:
        if not string:
            return string
        data = _encoded(string, self.output_charset)
        if self.body_encoding == BASE64:
            return _base64_body(data)
        if self.body_encoding == QP:
            return _quoted_body(data.decode("latin-1"))
        return data.decode("ascii")

    def body_encode(self, string: bytes) -> str | bytes:
        if not string:
            return string
        if self.body_encoding == BASE64:
            return _base64_body(string)
        return _quoted_body(string.decode("latin-1")) if self.body_encoding == QP else string
