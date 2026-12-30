"""Codecs and error handlers that a program adds, the handlers of Python itself, and files between encodings."""

import codecs
import io


def show_error(error: UnicodeError) -> None:
    for name in ("ignore", "replace", "backslashreplace", "xmlcharrefreplace", "namereplace", "strict"):
        handler = codecs.lookup_error(name)
        try:
            print(" ", name, handler(error))
        except (TypeError, UnicodeError) as problem:
            print(" ", name, type(problem).__name__, problem)


show_error(UnicodeEncodeError("ascii", "aé€𝄞\x01b", 1, 5, "why"))
show_error(UnicodeDecodeError("ascii", b"a\xff\x01b", 1, 3, "why"))
show_error(UnicodeTranslateError("aé\n", 1, 3, "why"))
print(codecs.replace_errors(UnicodeEncodeError("ascii", "éé", 0, 1, "why")))
try:
    codecs.lookup_error("nope")
except LookupError as error:
    print(error)


def in_places(error: UnicodeError) -> tuple[str | bytes, int]:
    if isinstance(error, UnicodeEncodeError):
        print("  encode", error.encoding, error.object, error.start, error.end, error.reason)
        return f"<{error.start}-{error.end}>", error.end
    if isinstance(error, UnicodeDecodeError):
        print("  decode", error.encoding, error.object, error.start, error.end, error.reason)
        return f"[{error.object[error.start:error.end].hex()}]", error.end
    raise error


codecs.register_error("places", in_places)
print("aéb€𝄞".encode("ascii", "places"), "aéb€𝄞".encode("cp1252", errors="places"), "aé".encode(errors="places"))
print(b"a\xff\xfeb\xe2\x82".decode("utf-8", "places"), bytearray(b"a\xff").decode("ascii", "places"))
print(str(b"\xe9t\xe9", "utf-8", "places"), codecs.encode("é", "ascii", "places"), codecs.decode(b"\x81", "cp1252", "places"))


def steps(place: int, given: str | bytes) -> None:
    def handler(error: UnicodeError) -> tuple[str | bytes, int]:
        return given, place

    codecs.register_error("steps", handler)
    for encoding in ("ascii", "latin-1", "cp1252"):
        try:
            print(place, given, "aé€b".encode(encoding, "steps"))
        except (IndexError, UnicodeError) as error:
            print(place, given, type(error).__name__, error)
    try:
        print(place, given, b"a\xffb".decode("ascii", "steps"))
    except (IndexError, TypeError) as error:
        print(place, given, type(error).__name__, error)


steps(-1, "x")
steps(99, "x")
steps(-99, "x")
steps(-1, b"\xff\xfe")
steps(-1, "ü")

seen: list[str] = []


def loud(text: str, errors: str = "strict") -> tuple[bytes, int]:
    return text.upper().encode("ascii", errors), len(text)


def quiet(data: bytes, errors: str = "strict") -> tuple[str, int]:
    return bytes(data).decode("ascii", errors).lower(), len(data)


def search(name: str) -> codecs.CodecInfo | None:
    seen.append(name)
    if name.replace("-", "_") == "my_up":
        return codecs.CodecInfo(loud, quiet, name="up")
    return None


codecs.register(search)
print("abc".encode("My-Up"), b"ABC".decode("my_up"), "x".encode("my_up"), codecs.lookup("my up").name)
print("é".encode("my_up", "replace"), codecs.getencoder("my_up")("abc"), codecs.getdecoder("my_up")(b"ABC"), seen)
for name in ("other", "Other One"):
    try:
        "abc".encode(name)
    except LookupError as error:
        print(error, seen[-1])
codecs.unregister(search)
try:
    b"abc".decode("my_up")
except LookupError as error:
    print(error)

with codecs.EncodedFile(io.BytesIO("aé\nb€\nc".encode()), "utf-16-le", "utf-8") as file:
    print(file.data_encoding, file.file_encoding, file.readline(), file.read(3), [line for line in file])
target = io.BytesIO()
recoder = codecs.EncodedFile(target, "latin-1", "utf-8")
recoder.write(b"a\xe9")
recoder.writelines([b"x", b"\xff"])
print(target.getvalue(), recoder.errors)
info = codecs.lookup("latin-1")
other = codecs.StreamRecoder(io.BytesIO(b"\xe9\xe8"), codecs.getencoder("utf-8"), codecs.getdecoder("utf-8"),
                             codecs.getreader("latin-1"), codecs.getwriter("latin-1"))
print(other.read(), other.data_encoding, info.encode("é"), info.decode(b"\xe9"))


class Counter(codecs.IncrementalEncoder):
    def encode(self, input: str, final: bool = False) -> bytes:
        return str(len(input)).encode()


counter = Counter()
print(counter.encode("four"), counter.errors, counter.getstate())
for call in (lambda: codecs.Codec().encode("x")[0], lambda: codecs.IncrementalEncoder().encode("x")):
    try:
        print(call())
    except NotImplementedError as error:
        print("not there", error)
decoder = codecs.getincrementaldecoder("utf-8")()
print(repr(decoder.decode(b"a\xe2\x82")), decoder.getstate())
decoder.setstate((b"\xe2", 0))
print(decoder.decode(b"\x82\xac"), isinstance(decoder, codecs.IncrementalDecoder))
