import mimetypes
import sys
from random import Random

numbers = Random(int(sys.argv[1]))
ENDS = [end for end in mimetypes.MimeTypes().types_map[1]] + [".gz", ".Z", ".bz2", ".xz", ".br", ".tgz", ".svgz", ".taz", ".mid", ".pct", ".GZ", ".TGZ", ".Html"]
STARTS = ["", "a", "/", "//h/", "http://h", "http://h/", "file:///", "data:", "c:", "C:\\", "x:y", "a b", "ä", ".", "..", "http://[::1]/", "http://u@h:80/", "ftp:"]
PARTS = ["a", ".", "/", "?", "#", ";", ",", "=", ":", "image/png", "text/x", "%2e", " ", "base64", "\\", "é"]
KINDS = ["text/html", "image/jpeg", "audio/midi", "TEXT/plain", "x/y", "application/octet-stream", "image/pict", "", "video/mpeg"]


def name() -> str:
    parts = [numbers.choice(STARTS)]
    for _ in range(numbers.randrange(6)):
        parts.append(numbers.choice(ENDS if numbers.random() < 0.6 else PARTS))
    return "".join(parts)


own = mimetypes.MimeTypes()
for step in range(3000):
    text, strict = name(), numbers.random() < 0.5
    print("==", repr(text), strict)
    try:
        print(mimetypes.guess_type(text, strict), own.guess_type(text, strict=strict))
    except ValueError as error:
        print(type(error).__name__, error)
    print(mimetypes.guess_file_type(text, strict=strict), own.guess_file_type(text))
    kind = numbers.choice(KINDS)
    if numbers.random() < 0.1:
        end = numbers.choice(ENDS)
        own.add_type(kind, end, strict)
        mimetypes.add_type(kind, end)
    print(own.guess_all_extensions(kind, strict), own.guess_extension(kind, strict))
    print(mimetypes.guess_all_extensions(kind, strict), mimetypes.guess_extension(kind, strict))
