# Messages: fields, bodies, types and parameters, and how all of it is written.
import email.charset
import email.errors
import email.policy
from collections.abc import Callable
from email.message import Message

def attempt(call: Callable[[], object]) -> None:
    try:
        print(repr(call()))
    except (ValueError, TypeError, LookupError, AssertionError, AttributeError, email.errors.MessageError) as error:
        print(type(error).__name__, error)

def made(kind: str | None = None, body: str | bytes | None = None, coding: str | None = None) -> Message:
    message = Message()
    if kind is not None:
        message["Content-Type"] = kind
    if body is not None:
        message.set_payload(body)
    if coding is not None:
        message["Content-Transfer-Encoding"] = coding
    return message

def show(message: Message) -> None:
    print(message.items(), repr(message.get_payload()))
    attempt(lambda: message.get_payload(decode=True))
    attempt(message.as_string)
    attempt(message.as_bytes)

def bodies() -> None:
    show(made())
    show(made(None, "hé"))
    show(made(None, b"h\xe9"))
    show(made("text/plain; charset=latin-1", b"h\xe9"))
    for charset in ("utf-8", "latin-1", "us-ascii"):
        message = made()
        attempt(lambda: message.set_payload("hé", charset))
        show(message)
    message = made()
    message.set_payload("abc", email.charset.Charset("us-ascii"))
    show(message)
    print(message.get_charset())
    parts = made("multipart/mixed")
    parts.attach(made("text/plain", "A"))
    parts.attach(made("text/plain", "B"))
    attempt(lambda: parts.get_payload(2))
    print(parts.is_multipart(), parts.get_payload(1).get_payload(), parts.get_payload(-1).get_payload())
    parts.set_boundary("BB")
    show_text = parts.as_string()
    print(show_text, parts.get_payload(decode=True))
    attempt(lambda: made("multipart/mixed", "text").as_string())
    attempt(lambda: made("multipart/mixed", "text").attach(made()))
    attempt(lambda: made().get_payload(0))
    attempt(lambda: made(None, "a").get_payload(0))
    for coding, body in (
        ("base64", "aGVsbG8="), ("base64", "aGVsbG8"), ("base64", "!!aGVs"), ("base64", "a"), ("BASE64", "YQ==\n"),
        ("quoted-printable", "a=20b=\nc=C3=A9"), ("x-uuencode", "begin 644 x\n#86)C\n \nend\n"), ("uue", "junk"),
        ("8bit", "h\xe9"), ("7bit", "x"), ("nono", "x"), ("base64", "aé"), ("quoted-printable", "é=20"),
    ):
        message = made(None, body, coding)
        attempt(lambda: message.get_payload(decode=True))
        print([type(defect).__name__ for defect in message.defects])

def fields() -> None:
    message = Message()
    message["A"] = "1"
    message["b"] = "2"
    message["a"] = "3"
    print(message["a"], message["B"], message["c"], len(message), "A" in message, "c" in message)
    print(message.keys(), message.values(), message.items(), list(message))
    print(message.get("A"), message.get("q", 5), message.get_all("a"), message.get_all("q"), message.get_all("q", []))
    del message["a"]
    del message["zz"]
    message.replace_header("B", "9")
    attempt(lambda: message.replace_header("zz", "9"))
    for name in ("", "a b", "a:b", "é", "a\n", "a\tb", "\x7f", "ok"):
        attempt(lambda: message.__setitem__(name, "v"))
    print(message.items())
    for value in ("a\nb", "a\n b", "hé", "x" * 100, "word " * 30, "a, b; " * 30):
        message = Message()
        message["S"] = value
        attempt(message.as_string)
        attempt(message.as_bytes)

def parts_of_fields() -> None:
    message = Message()
    message.add_header("CD", "attachment", filename="a b.txt")
    message.add_header("CD", "attachment", filename="é.txt")
    message.add_header("CD", "attachment", filename=("utf-8", "", "é.txt"))
    message.add_header("CD", "attachment", filename=("latin-1", "en", "é.txt"))
    message.add_header("CD", "a", b_c="x", d=None, e="x;y", f='a"b', g="")
    message.add_header("CD", "")
    print(message.items())
    print(message.as_string())
    kinds: tuple[str | None, ...] = (
        None, "text/html", 'TEXT/HTML; charset="UTF-8"', "text", "a/b/c", "", "text/html;", "a/b; x*0=1; x*1=2",
        'multipart/mixed; boundary="a b"', "text/plain; charset=utf-8''x", 'a/b; x="1;2"; y ; z=a=b; w=\'q\'',
        "text/plain; name*=utf-8''%C3%A9; charset*=latin-1'en'utf%2D8", 'a/b; x="a\\"b"', "a/b;x=1;X=2", "/x",
        "text/plain; charset", "text/plain; charset=é", " text/plain ", 'a/b; boundary="x  "', "a/b; name=n; filename=f",
    )
    for kind in kinds:
        message = made(kind)
        print(kind, message.get_content_type(), message.get_content_maintype(), message.get_content_subtype())
        print(message.get_params(), message.get_params(unquote=False), message.get_params(5, "none"))
        print(message.get_param("X"), message.get_param("x", unquote=False), message.get_param("nn", 7))
        print(message.get_filename(), message.get_boundary(), message.get_content_charset(), message.get_charsets())
        print(message.get_content_charset("k"), message.get_content_disposition())
    message = made("text/plain")
    print(message.get_default_type())
    message.set_default_type("message/rfc822")
    del message["content-type"]
    print(message.get_content_type())
    for text in ('attachment; filename="a.txt"', "INLINE", "attachment; filename*=utf-8''%C3%A9", "form-data; name=x", ""):
        message = Message()
        message["Content-Disposition"] = text
        print(message.get_filename(), message.get_content_disposition(), message.get_filename("none"))

def changes() -> None:
    message = made("text/plain")
    message.set_param("a", "1")
    message.set_param("a", "2 3")
    message.set_param("b", "x;y", requote=False)
    print(message.items())
    message.set_param("c", "é")
    message.set_param("d", "é", charset="utf-8", language="en")
    message.set_param("A", "9")
    message.set_param("e", "1", header="X-Y")
    message.set_param("e", "1", header="X-Y", replace=True)
    message.set_param("f", '"q"')
    message.set_param("g", "")
    print(message.items())
    message.del_param("a")
    message.del_param("zz")
    message.del_param("e", "X-Y")
    print(message.items())
    message.set_type("text/html")
    attempt(lambda: message.set_type("nono"))
    message.set_type("text/xml", requote=False)
    print(message.items())
    message = Message()
    message.set_type("text/html")
    print(message.items())
    message = Message()
    message.set_param("a", "b")
    print(message.items())
    attempt(lambda: Message().set_boundary("x"))
    for kind in ("multipart/mixed; a=b", "multipart/mixed; a=b; boundary=q; c=d"):
        message = made(kind)
        message["S"] = "1"
        message.set_boundary("x y")
        print(message.items())
        message.set_boundary("z")
        print(message.items())

def charsets() -> None:
    message = made("text/plain", "abc")
    for name in ("utf-8", "latin-1", None):
        message.set_charset(name)
        print(message.items(), message.get_payload(), message.get_charset())
    message = made("text/plain; charset=utf-8", "hé", "8bit")
    message.set_charset("utf-8")
    print(message.items(), message.get_payload())
    message = made("text/plain", b"h\xe9")
    message.set_charset("latin-1")
    print(message.items(), message.get_payload())

def policies() -> None:
    compat32 = email.policy.compat32
    print(compat32, compat32.clone(linesep="\r\n", max_line_length=5), compat32 + compat32.clone(raise_on_defect=True))
    print(repr(compat32.linesep), compat32.max_line_length, compat32.cte_type, compat32.raise_on_defect)
    print(compat32.mangle_from_, compat32.verify_generated_headers)
    print(compat32.header_source_parse(["A: b\n", " c\n"]), compat32.header_store_parse("A", "b"))
    print(compat32.header_fetch_parse("A", "b"), repr(compat32.fold("A", "word " * 20)), compat32.fold_binary("A", "b"))
    message = made("text/plain", "From me\n>From\nFrom you\r\nFrom")
    message["A"] = "x" * 30 + " " + "y" * 50 + " z"
    print(message.as_string())
    print(message.as_string(maxheaderlen=40), message.as_bytes())
    print(repr(message.as_string(policy=compat32.clone(linesep="\r\n", mangle_from_=True))))
    message = made(None, "b")
    print(message.get_unixfrom())
    message.set_unixfrom("From me")
    print(message.as_string(True), message.as_bytes(unixfrom=True), str(message) == message.as_string(), bytes(message))
    message.set_raw("A", "é")
    print(list(message.raw_items()))

bodies()
fields()
parts_of_fields()
changes()
charsets()
policies()
