# Later: BufferedIncrementalDecoder BufferedIncrementalEncoder ascii_decode ascii_encode charmap_build charmap_decode charmap_encode code_page_decode code_page_encode decoding_map encoding_map escape_decode escape_encode latin_1_decode latin_1_encode make_decoding_map make_encoding_map mbcs_decode mbcs_encode raw_unicode_escape_decode raw_unicode_escape_encode readbuffer_encode unicode_escape_decode unicode_escape_encode utf_16_be_decode utf_16_be_encode utf_16_decode utf_16_encode utf_16_ex_decode utf_16_le_decode utf_16_le_encode utf_32_be_decode utf_32_be_encode utf_32_decode utf_32_encode utf_32_ex_decode utf_32_le_decode utf_32_le_encode utf_7_decode utf_7_encode utf_8_decode utf_8_encode CodecInfo.incrementaldecoder CodecInfo.incrementalencoder CodecInfo.streamreader CodecInfo.streamwriter CodecInfo(streamreader) CodecInfo(streamwriter) CodecInfo(incrementalencoder) CodecInfo(incrementaldecoder)
# Text in all encodings, as a whole and in pieces.
from binascii import a2b_base64, a2b_qp, b2a_base64, b2a_qp, hexlify, unhexlify
from builtins.bytes import _bytes_decode, _decode_error, _decode_object, _encode_error, _encode_object
from builtins.bytes import _str_encode, _translate_object
from io import BufferedIOBase, open as _open_file
from typing import Callable, Iterable, Iterator, Literal, StrPath
from unicodedata import name as _name_of_letter
def CodecNumber(name: str) -> int: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

BOM_UTF8 = b"\xef\xbb\xbf"
BOM_UTF16_LE = b"\xff\xfe"
BOM_UTF16_BE = b"\xfe\xff"
BOM_UTF32_LE = b"\xff\xfe\0\0"
BOM_UTF32_BE = b"\0\0\xfe\xff"
BOM_UTF16 = BOM_UTF16_LE
BOM_UTF32 = BOM_UTF32_LE
BOM_LE = BOM_UTF16_LE
BOM_BE = BOM_UTF16_BE
BOM = BOM_UTF16
BOM32_LE = BOM_UTF16_LE
BOM32_BE = BOM_UTF16_BE
BOM64_LE = BOM_UTF32_LE
BOM64_BE = BOM_UTF32_BE

type _Hex = Literal["hex", "hex_codec"]
type _Base64 = Literal["base64", "base_64", "base64_codec"]
type _Quoted = Literal["quopri", "quopri_codec", "quotedprintable", "quoted_printable", "quoted-printable"]
type _Turned = Literal["rot13", "rot_13", "rot-13"]
type _Packed = Literal["bz2", "bz2_codec", "zip", "zlib", "zlib_codec", "uu", "uu_codec"]

def _turned(text: str) -> str:
    letters: list[str] = []
    for letter in text:
        code = ord(letter) | 32
        if 97 <= code <= 122 and ord(letter) < 128:
            letter = chr(ord(letter) + 13 if code < 110 else ord(letter) - 13)
        letters.append(letter)
    return "".join(letters)

def _in_lines(data: bytes) -> bytes:
    return b"".join([b2a_base64(data[at:at + 57]) for at in range(0, len(data), 57)])

def encode(obj: str, encoding: _Turned, errors: str = "strict") -> str:
    return _turned(obj)

def encode(obj: bytes | bytearray, encoding: _Hex, errors: str = "strict") -> bytes:
    return hexlify(obj)

def encode(obj: bytes | bytearray, encoding: _Base64, errors: str = "strict") -> bytes:
    return _in_lines(bytes(obj))

def encode(obj: bytes | bytearray, encoding: _Quoted, errors: str = "strict") -> bytes:
    return b2a_qp(obj, True)

def encode(obj: bytes | bytearray, encoding: _Packed, errors: str = "strict") -> bytes:
    RefuseLater(False, "this codec for bytes is not supported yet, and its module does the same")
    return b""

def encode(obj: str, encoding: str = "utf-8", errors: str = "strict") -> bytes:
    return obj.encode(encoding, errors)

def decode(obj: str, encoding: _Turned, errors: str = "strict") -> str:
    return _turned(obj)

def decode(obj: bytes | bytearray | str, encoding: _Hex, errors: str = "strict") -> bytes:
    return unhexlify(obj)

def decode(obj: bytes | bytearray | str, encoding: _Base64, errors: str = "strict") -> bytes:
    return a2b_base64(obj)

def decode(obj: bytes | bytearray | str, encoding: _Quoted, errors: str = "strict") -> bytes:
    return a2b_qp(obj)

def decode(obj: bytes | bytearray, encoding: _Packed, errors: str = "strict") -> bytes:
    RefuseLater(False, "this codec for bytes is not supported yet, and its module does the same")
    return b""

def decode(obj: bytes | bytearray, encoding: str = "utf-8", errors: str = "strict") -> str:
    return bytes(obj).decode(encoding, errors)

_NAMES = "utf-8 ascii iso8859-1 utf-8-sig utf-16 utf-16-le utf-16-be utf-32 utf-32-le utf-32-be unicode-escape raw-unicode-escape iso8859-2 iso8859-3 iso8859-4 iso8859-5 iso8859-6 iso8859-7 iso8859-8 iso8859-9 iso8859-10 iso8859-11 iso8859-13 iso8859-14 iso8859-15 iso8859-16 cp1250 cp1251 cp1252 cp1253 cp1254 cp1255 cp1256 cp1257 cp1258 cp437 cp850 cp852 cp855 cp858 cp862 cp866 cp874 koi8-r koi8-u mac-roman"

# The name that Python itself uses for an encoding.
def _name_of(encoding: str) -> str:
    number = CodecNumber(encoding)
    if number == -1:
        if _own_codec(encoding) is not None:
            raise LookupError(encoding)
        raise LookupError("unknown encoding: " + encoding)
    RefuseLater(number >= 0, "looking up a codec that isn't for text is not supported yet")
    return _NAMES.split(" ")[number]

class Codec:
    def encode(self, input: str, errors: str = "strict") -> tuple[bytes, int]:
        raise NotImplementedError

    def decode(self, input: bytes, errors: str = "strict") -> tuple[str, int]:
        raise NotImplementedError

class CodecInfo:
    def __init__(
        self, _name: str, encoder: Callable[[str, str], tuple[bytes, int]], decoder: Callable[[bytes, str], tuple[str, int]]
    ) -> None:
        self.name = _name
        self._encoder = encoder
        self._decoder = decoder

    def encode(self, input: str, errors: str = "strict", /) -> tuple[bytes, int]:
        return self._encoder(input, errors)

    def decode(self, input: bytes, errors: str = "strict", /) -> tuple[str, int]:
        return self._decoder(input, errors)

    def __repr__(self) -> str:
        return f"<codecs.CodecInfo object for encoding {self.name} at {id(self):#x}>"

def CodecInfo(
    encode: Callable[[str, str], tuple[bytes, int]],
    decode: Callable[[bytes, str], tuple[str, int]],
    streamreader: object = None,
    streamwriter: object = None,
    incrementalencoder: object = None,
    incrementaldecoder: object = None,
    name: str = "",
) -> CodecInfo:
    return CodecInfo(name, encode, decode)

def lookup(encoding: str, /) -> CodecInfo:
    if CodecNumber(encoding) == -1:
        own = _own_codec(encoding)
        if own is not None:
            return own
    name = _name_of(encoding)
    return CodecInfo(name, _Encoder(name), _Decoder(name))

class _Encoder:
    def __init__(self, name: str) -> None:
        self._name = name

    def __call__(self, input: str, errors: str = "strict", /) -> tuple[bytes, int]:
        return input.encode(self._name, errors), len(input)

class _Decoder:
    def __init__(self, name: str) -> None:
        self._name = name

    def __call__(self, input: bytes, errors: str = "strict", /) -> tuple[str, int]:
        return input.decode(self._name, errors), len(input)

def getencoder(encoding: str) -> _Encoder:
    return _Encoder(encoding if _own_codec(encoding) is not None else _name_of(encoding))

def getdecoder(encoding: str) -> _Decoder:
    return _Decoder(encoding if _own_codec(encoding) is not None else _name_of(encoding))

# What a program has added: functions that know codecs, the codecs found by them, and what to do about errors.
_searches: list[Callable[[str], CodecInfo | None]] = []
_own_codecs: dict[str, CodecInfo] = {}
_handlers: dict[str, Callable[[UnicodeError], tuple[str | bytes, int]]] = {}

def _own_codec(encoding: str) -> CodecInfo | None:
    if not _searches or CodecNumber(encoding) != -1:
        return None
    name = encoding.lower().replace(" ", "-")
    if name in _own_codecs:
        return _own_codecs[name]
    for search in _searches:
        found = search(name)
        if found is not None:
            _own_codecs[name] = found
            return found
    return None

# With this, `_str_encode_own` and `_bytes_decode_own` are what `encode` and `decode` mean.
def register(search_function: Callable[[str], CodecInfo | None], /) -> None:
    _searches.append(search_function)

def unregister(search_function: Callable[[str], CodecInfo | None], /) -> None:
    if search_function in _searches:
        _searches.remove(search_function)
        _own_codecs.clear()

# With this, `_str_encode_own` and `_bytes_decode_own` are what `encode` and `decode` mean.
def register_error(errors: str, handler: Callable[[UnicodeError], tuple[str | bytes, int]], /) -> None:
    RefuseLater(errors not in _KNOWN_ERRORS, "an error handler with the name of one of Python's own is not supported yet")
    _handlers[errors] = handler

_KNOWN_ERRORS = "strict ignore replace xmlcharrefreplace backslashreplace namereplace surrogateescape surrogatepass".split()

def lookup_error(errors: str, /) -> Callable[[UnicodeError], tuple[str | bytes, int]]:
    if errors in _handlers:
        return _handlers[errors]
    match errors:
        case "strict":
            return strict_errors
        case "ignore":
            return ignore_errors
        case "replace":
            return replace_errors
        case "xmlcharrefreplace":
            return xmlcharrefreplace_errors
        case "backslashreplace":
            return backslashreplace_errors
        case "namereplace":
            return namereplace_errors
    RefuseLater(not errors.startswith("surrogate"), "`errors` with half of a surrogate pair for each byte is not supported yet")
    raise LookupError(f"unknown error handler name '{errors}'")

# The end of what is wrong, and the letters, or no letters if they are bytes.
def _wrong_in(exception: UnicodeError) -> tuple[int, str]:
    if isinstance(exception, UnicodeEncodeError):
        return exception.end, _encode_object(exception)[exception.start:exception.end]
    if isinstance(exception, UnicodeTranslateError):
        return exception.end, _translate_object(exception)[exception.start:exception.end]
    if isinstance(exception, UnicodeDecodeError):
        return exception.end, ""
    _refuse(exception)
    return 0, ""

def _refuse(exception: UnicodeError) -> None:
    raise TypeError(f"don't know how to handle {type(exception).__name__} in error callback")

def strict_errors(exception: UnicodeError, /) -> tuple[str | bytes, int]:
    raise exception

def ignore_errors(exception: UnicodeError, /) -> tuple[str | bytes, int]:
    return "", _wrong_in(exception)[0]

def replace_errors(exception: UnicodeError, /) -> tuple[str | bytes, int]:
    end, letters = _wrong_in(exception)
    if isinstance(exception, UnicodeDecodeError):
        return "\ufffd", end
    return ("?" if isinstance(exception, UnicodeEncodeError) else "\ufffd") * len(letters), end

def xmlcharrefreplace_errors(exception: UnicodeError, /) -> tuple[str | bytes, int]:
    if not isinstance(exception, UnicodeEncodeError):
        _refuse(exception)
    end, letters = _wrong_in(exception)
    return "".join([f"&#{ord(letter)};" for letter in letters]), end

def _escaped(letter: str) -> str:
    code = ord(letter)
    return f"\\x{code:02x}" if code < 0x100 else f"\\u{code:04x}" if code < 0x10000 else f"\\U{code:08x}"

def backslashreplace_errors(exception: UnicodeError, /) -> tuple[str | bytes, int]:
    end, letters = _wrong_in(exception)
    if isinstance(exception, UnicodeDecodeError):
        letters = _bytes_decode(_decode_object(exception)[exception.start:end], "latin-1")
    return "".join([_escaped(letter) for letter in letters]), end

def namereplace_errors(exception: UnicodeError, /) -> tuple[str | bytes, int]:
    if not isinstance(exception, UnicodeEncodeError):
        _refuse(exception)
    end, letters = _wrong_in(exception)
    names = [(_name_of_letter(letter, ""), letter) for letter in letters]
    return "".join([f"\\N{{{name}}}" if name else _escaped(letter) for name, letter in names]), end

def _place_after(place: int, size: int) -> int:
    if place < 0:
        place += size
    if not 0 <= place <= size:
        raise IndexError(f"position {place} from error handler out of bounds")
    return place

# These take the place of `text.encode(...)` and `data.decode(...)` in programs with codecs or handlers of their own.
def _str_encode_own(text: str, encoding: str = "utf-8", errors: str = "strict") -> bytes:
    own = _own_codec(encoding)
    if own is not None:
        return own._encoder(text, errors)[0]
    handler = _handlers.get(errors)
    if handler is None:
        return _str_encode(text, encoding, errors)
    parts: list[bytes] = []
    at = 0
    while True:
        try:
            parts.append(_str_encode(text[at:], encoding))
            return b"".join(parts)
        except UnicodeEncodeError as error:
            start = at + error.start
            whole = _encode_error(error.encoding, text, start, at + error.end, error.reason)
        parts.append(_str_encode(text[at:start], encoding))
        given, place = handler(whole)
        at = _place_after(place, len(text))
        if isinstance(given, bytes):
            parts.append(given)
            continue
        try:
            parts.append(_str_encode(given, encoding))
        except UnicodeEncodeError:
            raise whole from None

def _bytes_decode_own[B: (bytes, bytearray)](data: B, encoding: str = "utf-8", errors: str = "strict") -> str:
    own = _own_codec(encoding)
    if own is not None:
        return own._decoder(bytes(data), errors)[0]
    handler = _handlers.get(errors)
    if handler is None:
        return _bytes_decode(data, encoding, errors)
    given = bytes(data)
    parts: list[str] = []
    at = 0
    while True:
        try:
            parts.append(_bytes_decode(given[at:], encoding))
            return "".join(parts)
        except UnicodeDecodeError as error:
            start = at + error.start
            whole = _decode_error(error.encoding, given, start, at + error.end, error.reason)
        has_mark = _name_of(encoding) in ("utf-8-sig", "utf-16", "utf-32")
        RefuseLater(not has_mark, "an own error handler for this encoding is not supported yet")
        parts.append(_bytes_decode(given[at:start], encoding))
        other, place = handler(whole)
        at = _place_after(place, len(given))
        if isinstance(other, bytes):
            raise TypeError("decoding error handler must return (str, int) tuple")
        parts.append(other)

# How many bytes at the end are only the start of a letter.
def _unfinished(data: bytes, name: str) -> int:
    if name == "utf-8":
        for size in range(1, min(3, len(data)) + 1):
            byte = data[-size]
            if byte >= 0xC0:
                needed = 2 if byte < 0xE0 else 3 if byte < 0xF0 else 4
                second = data[1 - size] if size > 1 else 0x90
                low = {0xE0: 0xA0, 0xF0: 0x90}.get(byte, 0x80)
                high = {0xED: 0x9F, 0xF4: 0x8F}.get(byte, 0xBF)
                is_start = 0xC2 <= byte <= 0xF4 and (size == 1 or low <= second <= high)
                return size if is_start and size < needed else 0
            if byte < 0x80:
                return 0
        return 0
    if name.startswith("utf-16"):
        rest = len(data) % 2
        last = data[len(data) - rest - 2:len(data) - rest]
        if len(last) == 2 and last[0 if name == "utf-16-be" else 1] & 0xFC == 0xD8:
            rest += 2
        return rest
    return len(data) % 4 if name.startswith("utf-32") else 0

class IncrementalDecoder:
    def __init__(self, errors: str = "strict") -> None:
        self.errors = errors

    def decode(self, input: bytes, final: bool = False) -> str:
        raise NotImplementedError

    def reset(self) -> None:
        pass

    def getstate(self) -> tuple[bytes, int]:
        return b"", 0

    def setstate(self, state: tuple[bytes, int]) -> None:
        pass

class IncrementalEncoder:
    def __init__(self, errors: str = "strict") -> None:
        self.errors = errors
        self.buffer = ""

    def encode(self, input: str, final: bool = False) -> bytes:
        raise NotImplementedError

    def reset(self) -> None:
        pass

    def getstate(self) -> int:
        return 0

    def setstate(self, state: int) -> None:
        pass

def _check_state(name: str) -> None:
    has_mark = name in ("utf-8-sig", "utf-16", "utf-32")
    RefuseLater(not has_mark, "the state of an encoding with a mark at its start is not supported yet")

class _PiecesOfBytes(IncrementalDecoder):
    def __init__(self, name: str, errors: str) -> None:
        super().__init__(errors)
        self._first = name
        self._name = name
        self._rest = b""

    def reset(self) -> None:
        self._name = self._first
        self._rest = b""

    def getstate(self) -> tuple[bytes, int]:
        _check_state(self._first)
        return self._rest, 0

    def setstate(self, state: tuple[bytes, int]) -> None:
        _check_state(self._first)
        self._rest = state[0]

    # The first bytes can say how the others are ordered. Returns whether that is known.
    def _begin(self, data: bytes, final: bool) -> bool:
        size = {"utf-8-sig": 3, "utf-16": 2, "utf-32": 4}.get(self._name, 0)
        if not size:
            return True
        if len(data) < size and not final and (size != 3 or BOM_UTF8.startswith(data)):
            return False
        start = data[:size]
        if size == 3:
            self._name = "utf-8"
        elif start == (BOM_UTF16_BE if size == 2 else BOM_UTF32_BE):
            self._name += "-be"
        else:
            self._name += "-le"
        if start in (BOM_UTF8, BOM_UTF16_LE, BOM_UTF16_BE, BOM_UTF32_LE, BOM_UTF32_BE):
            self._rest = data[size:]
        return True

    def decode(self, input: bytes, final: bool = False) -> str:
        self._rest += input
        if not self._begin(self._rest, final):
            return ""
        data = self._rest
        RefuseLater("escape" not in self._name, "pieces of text with escapes are not supported yet")
        end = len(data) if final else len(data) - _unfinished(data, self._name)
        text = data[:end].decode(self._name, self.errors)
        self._rest = data[end:]
        return text

class _PiecesOfText(IncrementalEncoder):
    def __init__(self, name: str, errors: str) -> None:
        super().__init__(errors)
        self._first = name
        self._name = name

    def reset(self) -> None:
        self._name = self._first

    def getstate(self) -> int:
        _check_state(self._first)
        return 0

    def setstate(self, state: int) -> None:
        _check_state(self._first)

    def encode(self, input: str, final: bool = False) -> bytes:
        data = input.encode(self._name, self.errors)
        # Only the first piece starts with a mark.
        self._name = {"utf-8-sig": "utf-8", "utf-16": "utf-16-le", "utf-32": "utf-32-le"}.get(self._name, self._name)
        return data

class _NewDecoder:
    def __init__(self, name: str) -> None:
        self._name = name

    def __call__(self, errors: str = "strict") -> _PiecesOfBytes:
        return _PiecesOfBytes(self._name, errors)

class _NewEncoder:
    def __init__(self, name: str) -> None:
        self._name = name

    def __call__(self, errors: str = "strict") -> _PiecesOfText:
        return _PiecesOfText(self._name, errors)

def getincrementaldecoder(encoding: str) -> _NewDecoder:
    return _NewDecoder(_name_of(encoding))

def getincrementalencoder(encoding: str) -> _NewEncoder:
    return _NewEncoder(_name_of(encoding))

def iterdecode(iterator: Iterable[bytes], encoding: str, errors: str = "strict") -> Iterator[str]:
    decoder = getincrementaldecoder(encoding)(errors)
    for input in iterator:
        output = decoder.decode(input)
        if output:
            yield output
    output = decoder.decode(b"", True)
    if output:
        yield output

def iterencode(iterator: Iterable[str], encoding: str, errors: str = "strict") -> Iterator[bytes]:
    encoder = getincrementalencoder(encoding)(errors)
    for input in iterator:
        output = encoder.encode(input)
        if output:
            yield output

class StreamWriter:
    def __init__(self, stream: BufferedIOBase, name: str, errors: str) -> None:
        self.stream = stream
        self.errors = errors
        self._encoder = _PiecesOfText(name, errors)

    def write(self, object: str) -> None:
        self.stream.write(self._encoder.encode(object))

    def writelines(self, list: Iterable[str]) -> None:
        self.write("".join(list))

    def reset(self) -> None:
        self._encoder.reset()

    def flush(self) -> None:
        self.stream.flush()

    def close(self) -> None:
        self.stream.close()

    def __enter__(self) -> "StreamWriter":
        return self

    def __exit__(self, type: type[BaseException] | None, value: BaseException | None, tb: object) -> None:
        self.stream.close()

class StreamReader:
    def __init__(self, stream: BufferedIOBase, name: str, errors: str) -> None:
        self.stream = stream
        self.errors = errors
        self._decoder = _PiecesOfBytes(name, errors)
        self._text = ""

    def reset(self) -> None:
        self._decoder.reset()
        self._text = ""

    # Reads the next bytes. Returns whether there were any.
    def _more(self, size: int) -> bool:
        data = self.stream.read(size)
        if data:
            self._text += self._decoder.decode(data)
        return len(data) > 0

    def read(self, size: int = -1) -> str:
        if size < 0:
            self._more(-1)
            size = len(self._text)
        while len(self._text) < size and self._more(size):
            pass
        text = self._text[:size]
        self._text = self._text[size:]
        return text

    def readline(self, size: int | None = None, keepends: bool = True) -> str:
        RefuseLater(size is None, "`readline` with a size is not supported yet here")
        while True:
            lines = self._text.splitlines(True)
            # The last one can go on, and so can the end of a line with two letters.
            if len(lines) > 1 or lines and lines[0].endswith("\n") or not self._more(72):
                break
        if not lines:
            return ""
        self._text = self._text[len(lines[0]):]
        return lines[0] if keepends else lines[0].splitlines()[0]

    def readlines(self, sizehint: int | None = None, keepends: bool = True) -> list[str]:
        return self.read().splitlines(keepends)

    def __iter__(self) -> "StreamReader":
        return self

    def __next__(self) -> str:
        line = self.readline()
        if not line:
            raise StopIteration
        return line

    def seek(self, offset: int, whence: int = 0) -> None:
        self.stream.seek(offset, whence)
        self.reset()

    def close(self) -> None:
        self.stream.close()

    def __enter__(self) -> "StreamReader":
        return self

    def __exit__(self, type: type[BaseException] | None, value: BaseException | None, tb: object) -> None:
        self.stream.close()

class _NewReader:
    def __init__(self, name: str) -> None:
        self._name = name

    def __call__(self, stream: BufferedIOBase, errors: str = "strict") -> StreamReader:
        return StreamReader(stream, self._name, errors)

class _NewWriter:
    def __init__(self, name: str) -> None:
        self._name = name

    def __call__(self, stream: BufferedIOBase, errors: str = "strict") -> StreamWriter:
        return StreamWriter(stream, self._name, errors)

def getreader(encoding: str) -> _NewReader:
    return _NewReader(_name_of(encoding))

def getwriter(encoding: str) -> _NewWriter:
    return _NewWriter(_name_of(encoding))

class StreamReaderWriter:
    def __init__(self, stream: BufferedIOBase, name: str, errors: str, encoding: str) -> None:
        self.stream = stream
        self.reader = StreamReader(stream, name, errors)
        self.writer = StreamWriter(stream, name, errors)
        self.errors = errors
        self.encoding = encoding

    @property
    def closed(self) -> bool:
        return self.stream.closed

    def read(self, size: int = -1) -> str:
        return self.reader.read(size)

    def readline(self, size: int | None = None) -> str:
        return self.reader.readline(size)

    def readlines(self, sizehint: int | None = None) -> list[str]:
        return self.reader.readlines(sizehint)

    def __iter__(self) -> "StreamReaderWriter":
        return self

    def __next__(self) -> str:
        return next(self.reader)

    def write(self, data: str) -> None:
        self.writer.write(data)

    def writelines(self, list: Iterable[str]) -> None:
        self.writer.writelines(list)

    def reset(self) -> None:
        self.reader.reset()
        self.writer.reset()

    def seek(self, offset: int, whence: int = 0) -> None:
        self.stream.seek(offset, whence)
        self.reader.reset()
        if whence == 0 and offset == 0:
            self.writer.reset()

    def tell(self) -> int:
        return self.stream.tell()

    def flush(self) -> None:
        self.stream.flush()

    def close(self) -> None:
        self.stream.close()

    def __enter__(self) -> "StreamReaderWriter":
        return self

    def __exit__(self, type: type[BaseException] | None, value: BaseException | None, tb: object) -> None:
        self.stream.close()

# A file in one encoding whose bytes a program sees in another one.
class StreamRecoder:
    def __init__(
        self,
        stream: BufferedIOBase,
        encode: Callable[[str, str], tuple[bytes, int]],
        decode: Callable[[bytes, str], tuple[str, int]],
        Reader: Callable[[BufferedIOBase, str], StreamReader],
        Writer: Callable[[BufferedIOBase, str], StreamWriter],
        errors: str = "strict",
    ) -> None:
        self.stream = stream
        self.encode = encode
        self.decode = decode
        self.reader = Reader(stream, errors)
        self.writer = Writer(stream, errors)
        self.errors = errors
        self.data_encoding = "unknown"
        self.file_encoding = "unknown"

    def read(self, size: int = -1) -> bytes:
        return self.encode(self.reader.read(size), self.errors)[0]

    def readline(self, size: int | None = None) -> bytes:
        return self.encode(self.reader.readline(size), self.errors)[0]

    def readlines(self, sizehint: int | None = None) -> list[bytes]:
        return self.encode(self.reader.read(), self.errors)[0].splitlines(keepends=True)

    def __iter__(self) -> "StreamRecoder":
        return self

    def __next__(self) -> bytes:
        return self.encode(next(self.reader), self.errors)[0]

    def write(self, data: bytes) -> None:
        self.writer.write(self.decode(data, self.errors)[0])

    def writelines(self, list: Iterable[bytes]) -> None:
        self.write(b"".join(list))

    def reset(self) -> None:
        self.reader.reset()
        self.writer.reset()

    def seek(self, offset: int, whence: int = 0) -> None:
        self.reader.seek(offset, whence)
        self.writer.reset()

    def flush(self) -> None:
        self.stream.flush()

    def close(self) -> None:
        self.stream.close()

    def __enter__(self) -> "StreamRecoder":
        return self

    def __exit__(self, type: type[BaseException] | None, value: BaseException | None, tb: object) -> None:
        self.stream.close()

def EncodedFile(
    file: BufferedIOBase, data_encoding: str, file_encoding: str | None = None, errors: str = "strict"
) -> StreamRecoder:
    other = data_encoding if file_encoding is None else file_encoding
    name, others = _name_of(data_encoding), _name_of(other)
    recoder = StreamRecoder(file, _Encoder(name), _Decoder(name), _NewReader(others), _NewWriter(others), errors)
    recoder.data_encoding = data_encoding
    recoder.file_encoding = other
    return recoder

def _in_bytes(filename: StrPath, mode: str) -> BufferedIOBase:
    match mode.replace("b", "").replace("t", ""):
        case "r" | "":
            return _open_file(filename, "rb")
        case "w":
            return _open_file(filename, "wb")
        case "a":
            return _open_file(filename, "ab")
        case "x":
            return _open_file(filename, "xb")
        case "r+":
            return _open_file(filename, "r+b")
        case "w+":
            return _open_file(filename, "w+b")
    RefuseLater(False, "this mode is not supported yet for `codecs.open`")
    return _open_file(filename, "rb")

def open(filename: StrPath, mode: str = "r", encoding: str | None = None, errors: str = "strict", buffering: int = -1) -> StreamReaderWriter:
    RefuseLater(encoding is not None, "`codecs.open` without an encoding is not supported yet, but `open` does the same")
    own = encoding or ""
    file = _in_bytes(filename, mode)
    return StreamReaderWriter(file, _name_of(own), errors, own)
