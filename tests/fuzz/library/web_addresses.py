import sys
from random import Random
from urllib.parse import parse_qsl, quote, quote_plus, unquote, unquote_plus, unquote_to_bytes, urldefrag, urljoin, urlparse, urlsplit, urlunsplit

numbers = Random(int(sys.argv[1]))
PIECES = [
    "http", "https", "file", "x", "mailto", "sip", "ftp", ":", ":", "/", "/", "//", "//", "?", "#", ";", "a", "B", "..", ".", "@", "[", "]", "::1", "80", "[::1]",
    "=", "&", "%", "%41", "%c3%A9", "é", "%ff", "+", " ", "\n", "\t", "\x01", "1.2.3.4", "[v1.x]", "\uff1a", "\u00df", "99999", "%e", "~", "tel:", "g", "\\", "",
]


def text(most: int) -> str:
    return "".join([numbers.choice(PIECES) for _ in range(numbers.randrange(most))])


for _ in range(1500):
    url = text(12)
    if numbers.random() < 0.5:
        url = numbers.choice(["http://", "//", "https://h/", "file:///", "http://u:p@h:1/"]) + url
    try:
        parts = urlparse(url, allow_fragments=numbers.random() < 0.8)
        print(parts, parts.geturl(), parts.username, parts.password, parts.hostname, urldefrag(url), urlunsplit(urlsplit(url)))
        print(parts.port)
    except ValueError as error:
        print(repr(url), error)
    other = text(7)
    try:
        print(repr(url), repr(other), repr(urljoin(url, other)), repr(urljoin("http://a/b/c/d;p?q#f", other)), repr(urljoin(other, url)))
    except ValueError as error:
        print(repr(url), repr(other), error)
    print(repr(quote(url)), quote_plus(url, "?/"), repr(unquote(url)), repr(unquote_plus(url)), unquote_to_bytes(url), quote(url, "%é", "latin-1", "replace"))
    try:
        print(parse_qsl(url, numbers.random() < 0.5, numbers.random() < 0.2, separator=numbers.choice(["&", ";", "%"])))
    except ValueError as error:
        print(error)
