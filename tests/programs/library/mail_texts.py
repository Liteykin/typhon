# The texts of mail: encodings, character sets, headers, addresses and dates.
import datetime
import email.base64mime
import email.charset
import email.errors
import email.header
import email.quoprimime
import email.utils
from collections.abc import Callable

def attempt(call: Callable[[], object]) -> None:
    try:
        print(repr(call()))
    except (ValueError, TypeError, LookupError, email.errors.MessageError) as error:
        print(type(error).__name__, error)

def base64_texts() -> None:
    for data in (b"", b"abc", b"x" * 100, b"\xff\x00"):
        attempt(lambda: email.base64mime.body_encode(data))
        attempt(lambda: email.base64mime.body_encode(data, 20, "\r\n"))
        attempt(lambda: email.base64mime.header_encode(data))
        attempt(lambda: email.base64mime.header_length(data))
        attempt(lambda: email.quoprimime.header_encode(data))
        attempt(lambda: email.quoprimime.header_encode(data, "utf-8"))
        attempt(lambda: email.quoprimime.header_length(data))
        attempt(lambda: email.quoprimime.body_length(data))
    attempt(lambda: email.base64mime.header_encode("é", "utf-8"))
    for text in ("", "YWJj", "YWJj\n", "YWJ", "!!", "YW Jj"):
        attempt(lambda: email.base64mime.decode(text))
        attempt(lambda: email.base64mime.body_decode(text))

def quoted_texts() -> None:
    plain = (
        "", "abc", "a=b", "a b\n", "a \nb\t\n", "é", "x" * 80, "x" * 75 + "=", "a\r\nb", "a\rb", " ", "\n", "a\n",
        "ab \n\n c", "word " * 30, "\x00\x7f", "=\n", "=3D " * 30, "x" * 76 + "\n" + "y" * 77, "\t",
    )
    for text in plain:
        attempt(lambda: email.quoprimime.body_encode(text))
        attempt(lambda: email.quoprimime.body_encode(text, 20))
        attempt(lambda: email.quoprimime.body_encode(text, 76, "\r\n"))
        attempt(lambda: email.quoprimime.decode(email.quoprimime.body_encode(text)))
    attempt(lambda: email.quoprimime.body_encode("a", 3))
    for text in ("a=20b", "a=\nb", "a=", "=zz", "=4", "a =\n b", "a  \nb  ", "=E9=\r\n", "a=3D\n", "x\n\ny", "=="):
        attempt(lambda: email.quoprimime.decode(text))
        attempt(lambda: email.quoprimime.decode(text, "\r\n"))
    print(repr(email.quoprimime.header_decode("a_b=20c=E9=zz=4_")), repr(email.quoprimime.unquote("=41")))
    print(email.quoprimime.quote("é"), [i for i in range(256) if not email.quoprimime.header_check(i)])

def character_sets() -> None:
    names = ("us-ascii", "utf-8", "UTF8", "latin_1", "iso-8859-1", "iso-8859-15", "koi8-r", "cp1252", "ascii", "x-odd")
    for name in names:
        charset = email.charset.Charset(name)
        print(charset, repr(charset), charset.input_charset, charset.header_encoding, charset.body_encoding)
        print(charset.output_charset, charset.input_codec, charset.output_codec, charset.get_output_charset())
        print(charset == name, charset == email.charset.Charset("utf-8"))
    latin = email.charset.Charset("latin-1")
    print(latin.header_encode("dé a"), latin.body_encode("é" * 5), latin.get_body_encoding())
    print(email.charset.Charset("utf-8").header_encode("dé a"), repr(email.charset.Charset("utf-8").body_encode("é")))
    attempt(lambda: email.charset.Charset("é"))
    attempt(lambda: email.charset.add_charset("mine", email.charset.QP, email.charset.SHORTEST))
    email.charset.add_charset("mine", email.charset.QP, email.charset.BASE64, "utf-8")
    email.charset.add_alias("my-own", "mine")
    email.charset.add_codec("mine", "latin-1")
    mine = email.charset.Charset("MY-OWN")
    print(mine, mine.output_charset, mine.header_encode("é"))

def headers() -> None:
    values = (
        "plain", "=?utf-8?q?caf=C3=A9?=", "=?iso-8859-1?B?6Q==?= and =?utf-8?b?w6k=?=", "a =?utf-8?q?b?=c", "=?x?y?z?=",
        "=?utf-8?q?a?= =?utf-8?q?b?=", "=?utf-8?q?a?=\n =?latin-1?q?b_c?= d", "=?utf-8*en?q?a?=", "=?utf-8?b?YQ?=", "",
    )
    for value in values:
        print(value.replace("\n", "|"), email.header.decode_header(value))
        attempt(lambda: str(email.header.make_header(email.header.decode_header(value))))
    attempt(lambda: email.header.decode_header("=?utf-8?b?YWJjZ?="))
    for size in (None, 76, 40, 0):
        header = email.header.Header("Grüße aus Köln " * 4, "utf-8", size, "Subject")
        header.append("and plain words, " * 3)
        header.append("ein Stück", "iso-8859-1")
        print(header.encode())
        print(header.encode(linesep="\r\n").count("\r\n"), str(header) == str(header), header == str(header))
    print(email.header.Header("word " * 30, header_name="To").encode())
    print(email.header.Header("a, b; c, " * 12, continuation_ws="\t").encode(splitchars=";,", maxlinelen=30))
    print(repr(str(email.header.Header(b"\xc3\xa9", "utf-8"))), email.header.Header("é").encode())
    attempt(lambda: email.header.Header("é", "us-ascii").encode())
    attempt(lambda: email.header.Header(b"\xff", "utf-8"))
    attempt(lambda: email.header.Header("a\nb: c").encode())

def addresses() -> None:
    fields = (
        "a@b", "Ann <a@b.c>", '"Ann, B." <a@b>', "a@b (Ann)", "Ann B", "", "<a@b>", "a@b, c@d", "Ann <a@b", "a b@c",
        'Ann "the" B <a@b>', "=?utf-8?q?A?= <a@b>", "group: a@b, Bo <c@d>;", "<@x,@y:a@b>", '"a b"@c', "a@[1.2.3.4]",
        "a(x)b@c", "a.b.@c", "Ann (x) <a@b> (y)", "a@b@c", "a <b@c> d", ",", "Ann\\ B <a@b>", '"a\\"b" <c@d>',
    )
    for field in fields:
        print(repr(field), email.utils.parseaddr(field), email.utils.parseaddr(field, strict=False))
    print(email.utils.getaddresses(["a@b, Ann <c@d>", '"X, Y" <e@f>', "", "bad <", "g: h@i;"]))
    print(email.utils.getaddresses(["a@b, Ann <c@d>", "bad <", "g: h@i;"], strict=False))
    for pair in (("", "a@b"), ("Ann", "a@b"), ("Ann, B", "a@b"), ('a"b\\', "a@b"), ("É", "a@b")):
        print(email.utils.formataddr(pair), email.utils.formataddr(pair, "latin-1"))
    attempt(lambda: email.utils.formataddr(("a", "é@b")))
    print(email.utils.unquote('"a\\"b"'), email.utils.unquote("<a>"), email.utils.quote('a"\\'))

def dates() -> None:
    texts = (
        "Mon, 20 Nov 1995 19:12:08 -0500", "20 Nov 95 1:2", "Mon, 20 Nov 1995 19:12:08 -0000", "20 Nov 1995 19.12.08 EST",
        "x", "", "Nov 20 1995 1:2:3 +0130", "Mon 20-Nov-1995 19:12 GMT", "1 Jan 69 0:0:0 +0000", "1 Jan 68 0:0 Z",
        "Mon, 32 Nov 1995 19:12:08", "20 November 1995 25:00:00 +0000", "Mon, 20 Nov 1995 19:12:08 -0500 (EST)",
    )
    for text in texts:
        print(repr(text), email.utils.parsedate(text), email.utils.parsedate_tz(text))
        attempt(lambda: email.utils.parsedate_to_datetime(text))
    print(email.utils.mktime_tz((1995, 11, 20, 19, 12, 8, 0, 1, -1, -18000)))
    print(email.utils.formatdate(0), email.utils.formatdate(1e9, usegmt=True))
    moment = datetime.datetime(2024, 2, 29, 1, 2, 3)
    east = datetime.timezone(datetime.timedelta(hours=5, minutes=30))
    print(email.utils.format_datetime(moment), email.utils.format_datetime(moment.replace(tzinfo=east)))
    utc = moment.replace(tzinfo=datetime.UTC)
    print(email.utils.format_datetime(utc), email.utils.format_datetime(utc, usegmt=True))
    attempt(lambda: email.utils.format_datetime(moment, usegmt=True))
    print(email.utils.localtime(utc) == utc, email.utils.make_msgid("x", "y").endswith(".x@y>"))

def parameters() -> None:
    print(email.utils.encode_rfc2231("a b/é", "utf-8", "en"), email.utils.encode_rfc2231("a b"))
    print(email.utils.decode_rfc2231("utf-8'en'a%20b"), email.utils.decode_rfc2231("ab"))
    print(email.utils.decode_params([("a", ""), ("n*0*", "utf-8''a%C3"), ("n*1*", "%A9"), ("t*", "''x"), ("o", '"q"')]))
    print(email.utils.collapse_rfc2231_value(("latin-1", "", "a\xe9")), email.utils.collapse_rfc2231_value('"x"'))

base64_texts()
quoted_texts()
character_sets()
headers()
addresses()
dates()
parameters()
