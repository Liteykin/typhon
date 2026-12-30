"""`urllib.parse`: addresses taken apart, put together and quoted."""

import sys
import urllib.parse
from urllib.parse import ParseResult, SplitResult, parse_qs, parse_qsl, quote, quote_plus, unquote, unquote_plus, unquote_to_bytes
from urllib.parse import urldefrag, urlencode, urljoin, urlparse, urlsplit, urlunparse, urlunsplit

url = urlparse("http://User:Pass@Example.COM:8080/a/b;p?q=1&r=2#frag")
print(url)
print(url.scheme, url.netloc, url.path, url.params, url.query, url.fragment, url.username, url.password, url.hostname, url.port, url[1], len(url))
print(url.geturl(), url._replace(scheme="https", netloc="other").geturl(), url == urlparse(url.geturl()), url._asdict())
for text in ["//a/b", "a/b", "x:y", "mailto:a@b.c", "http://[::1%eth0]:80/", "HTTP://a?b#c?d", "1http://a", "", "  http://a\n/b\t", "file:///etc/x", "http://a:/", "a;b;c"]:
    parts = urlsplit(text)
    print(repr(text), parts, parts.hostname, parts.port, parts.username, parts.geturl(), urlparse(text).params)
print(urlsplit("a/b", "http"), urlsplit("a#b", allow_fragments=False), urlparse("//a/b", scheme="ftp").geturl())
print(urlunparse(("http", "a", "/b", "p", "q", "f")), urlunsplit(["https", "a", "b", "", ""]), urlunsplit(("", "", "//x", "", "")), urlunsplit(url[:3] + ("", "")))
print(SplitResult("a", "b", "c", "d", "e").geturl(), ParseResult("a", "b", "c", "d", "e", "f").geturl(), urldefrag("http://a/b?c#d"), urldefrag("x").url)
for text in ["g", "./g", "g/", "/g", "//g", "?y", "g?y", "#s", "g#s", ";x", "", ".", "./", "..", "../", "../g", "../../../g", "g;x=1/../y", "http:g", "https://x/y", "g?", "#"]:
    print(text, urljoin("http://a/b/c/d;p?q", text), urljoin("a/b", text), urljoin("http://a", text))

print(quote("a b/é~&%"), quote("a b/é", safe=""), quote_plus("a b/é+"), quote(b"\x00\xff/"), quote("é", encoding="latin-1"), quote("a%b", "%"))
print(unquote("a%20b%C3%A9%FF%zz%4"), unquote_plus("a+b%2B"), unquote_to_bytes("a%20\u00e9%ff"), unquote("%e9", encoding="latin-1"), unquote("é%C3%A9é"))
print(parse_qs("a=1&b=&a=2&c"), parse_qs("a=1&b=&c", keep_blank_values=True), parse_qsl("a=1;b=2", separator=";"), parse_qsl("a=%41%zz+b%e9&%C3%A9=x"))
print(urlencode({"a": 1, "b": "x y", "é": None}), urlencode({"a": [1, "b"], "c": 3.5, "d": "xy"}, doseq=True), urlencode([("a", "1"), ("a", "2 &")]))
print(urlencode({"a": "b/c d"}, safe="/", quote_via=quote), urlencode({"a": b"\xff "}), urlencode({"a": [1, 2]}), urlencode({}))
print(urllib.parse.uses_netloc[:3], "http" in urllib.parse.uses_params)
print(urldefrag("http://a/b?c#d").geturl(), urldefrag("x").geturl(), url.username, urlsplit("http://u:p@h").password, urlsplit("http://u@h").password, urljoin("", "b"), quote(""), unquote(b"a%20%ff"), parse_qsl(""))


def problem(what: str) -> None:
    try:
        match what:
            case "field":
                print(parse_qsl("a=1&b", strict_parsing=True))
            case "many":
                print(parse_qsl("a=1&b=2&c=3", max_num_fields=2))
            case "separator":
                print(parse_qsl("a=1", separator=""))
            case "quote":
                print(quote("\u20ac", encoding="latin-1"))
            case "bytes":
                print(quote(b"a", encoding="utf-8"))
            case "bytes in a way":
                print(quote(b"a", errors="ignore"))
            case "unquote":
                print(unquote("%ff", errors="strict"))
            case _:
                print(urlsplit(what), urlsplit(what).port)
    except (ValueError, TypeError) as error:
        print(what, type(error).__name__, error)


for what in ["field", "many", "separator", "quote", "bytes", "bytes in a way", "unquote", "http://a:b/", "http://a:99999/", "http://a:-1/", "http://[::1/", "http://a]/", "http://[1]/"]:
    problem(what)
for what in ["http://[1.2.3.4]/", "http://[v1.a]/", "http://[v.a]/", "http://[::1]a/", "http://a[::1]/", "http://\u2100.com/", *sys.argv[1:]]:
    problem(what)
