# Reading messages: headers, parts within parts, what is wrong with them, and reading in pieces.
import email
import email.errors
import email.generator
import email.iterators
import email.policy
import io
from collections.abc import Callable
from email.feedparser import BytesFeedParser, FeedParser
from email.message import Message
from email.parser import BytesHeaderParser, BytesParser, HeaderParser, Parser

FIRST = "Content-Type: multipart/mixed; boundary=X\n"
INNER = "Content-Type: multipart/alternative; boundary=Y\n"

TEXTS = (
    "A: 1\nB:2\n  more\nC :3\n\nbody\nline2\n", "A: 1\r\nB: 2\r\n\t x\r\n\r\nbody\r\n", "From me now\nA: 1\n\nbody",
    " x\nA: 1\n\nb", "A: 1\nno header\nB: 2\n\nb", "A: 1\nFrom x\nB: 1\n\nb", "A: 1\nFrom x\n\nb", ": x\nA: 1\n\nb",
    "", "\n", "\n\nb", "body only", "A: 1", "A: 1\n", "A:\n\nb", "A: \n x\n\nb", "A: 1  \n\nb", "A: 1\rB: 2\r\rbody\r",
    f"{FIRST}\npre\n--X\nA: 1\n\none\n--X\n\ntwo\n\n--X--\nepi\nlogue\n", f"{FIRST}\n--X\n\none\n--X--",
    f"{FIRST}\n--X\n\none\n--X--\n", f"{FIRST}\n--X\n\none\n--X--\n\nepi", f"{FIRST}\n--X\n\none\n",
    f"{FIRST}\nnothing\nhere\n", "Content-Type: multipart/mixed\n\n--X\n\none\n--X--\n",
    f"{FIRST}Content-Transfer-Encoding: base64\n\n--X\n\none\n--X--\n",
    f"{FIRST}\n--X\n--X  \n{INNER}\np\n--Y\n\n1\n--Y\n\n2\n--Y--\ne\n\n--X\n\nz\n--X--\n",
    f"{FIRST}\n--X\n{INNER}\n--Y\n\n1\n--X\n\nz\n--X--\n", f"{FIRST}\n--X\n{INNER}\n--Y\n\n1\n--Y--\n\n--X--\n",
    f"{FIRST}\n--X\n{INNER}\n--Y\n\n1\n--Y--\n--X--\n",
    "Content-Type: multipart/digest; boundary=X\n\n--X\n\nS: 1\n\nin\n--X\n\nS: 2\n\nin2\n--X--\n",
    "Content-Type: message/rfc822\n\nS: 1\n\ninner\n", "Content-Type: message/rfc822\n\n",
    "Content-Type: message/delivery-status\n\nA: 1\nB: 2\n\nC: 3\n\nD: 4\n",
    "Content-Type: message/delivery-status\n\nA: 1\n\n\nC: 3\n", "Content-Type: message/partial\n\nA: 1\n\nx",
    "Content-Type: text/plain\n\n--X\nFrom y\n", 'Content-Type: multipart/mixed; boundary="a b"\n\n--a b\n\n1\n--a b--\n',
    f"{FIRST}\n--X\nA: 1\n--X\n\n2\n--X--\n", f"{FIRST}\n--Xa\n--X\n\n2\n--X-- x\n--X--x\n--X--\t \n",
    f"{FIRST}\npre\n--X\n\none\n\n--X--\n".replace("\n", "\r\n"), f"{FIRST}\n\n--X--\n", f"{FIRST}\n--X--\n",
    "A\x7f: 1\n\nb", "A b: 1\n\nb", "A: é\n\né",
)

def attempt(call: Callable[[], object]) -> None:
    try:
        print(repr(call()))
    except (ValueError, TypeError, LookupError, email.errors.MessageError) as error:
        print(type(error).__name__, error)

def show(message: Message, depth: int = 0) -> None:
    defects = [(type(defect).__name__, defect.line, str(defect)) for defect in message.defects]
    print(" " * depth, message.items(), repr(message.preamble), repr(message.epilogue), message.get_unixfrom())
    print(" " * depth, message.get_default_type(), defects)
    if message.is_multipart():
        for part in message.get_payload():
            show(part, depth + 2)
    else:
        print(" " * depth, repr(message.get_payload()))

def texts() -> None:
    for text in TEXTS:
        print("=", repr(text))
        message = email.message_from_string(text)
        show(message)
        attempt(message.as_string)
        attempt(lambda: message.as_string(unixfrom=True) == message.as_string())
        attempt(message.as_bytes)
    for data in (b"A: \xe9\n\n\xe9", b"Content-Type: text/plain; charset=latin-1\nS: a\xe9 b\n\n\xe9\n"):
        message = email.message_from_bytes(data)
        print(repr(message.get_payload()), message.get_payload(decode=True), str(message["S"]), type(message["A"]))
        attempt(message.as_bytes)
        attempt(message.as_string)

def ways() -> None:
    text = TEXTS[18]
    show(HeaderParser().parsestr(text))
    show(Parser().parsestr(text, headersonly=True))
    show(Parser().parse(io.StringIO(text)))
    show(BytesParser().parsebytes(text.encode()))
    show(BytesHeaderParser().parse(io.BytesIO(text.encode())))
    show(email.message_from_file(io.StringIO(text)))
    show(email.message_from_binary_file(io.BytesIO(text.encode())))
    parser = FeedParser()
    for piece in ("A: 1\n", "\nbo", "dy"):
        parser.feed(piece)
    show(parser.close())
    binary = BytesFeedParser()
    for data in (b"A: 1\r", b"\n\r\nbo", b"dy"):
        binary.feed(data)
    show(binary.close())
    strict = email.policy.compat32.clone(raise_on_defect=True)
    attempt(lambda: email.message_from_string(TEXTS[3], policy=strict))
    attempt(lambda: email.message_from_string(TEXTS[22], policy=strict))

class Note(Message):
    def title(self) -> str:
        return f"note {self['A']}"

def parts() -> None:
    message = email.message_from_string(TEXTS[26])
    print([part.get_content_type() for part in message.walk()])
    print(list(email.iterators.body_line_iterator(message)))
    print([part.get_payload() for part in email.iterators.typed_subpart_iterator(message)])
    print(len(list(email.iterators.typed_subpart_iterator(message, "multipart", "alternative"))))
    note = email.message_from_string("A: 5\n\nx", Note)
    print(note.title(), note.get_payload())
    out = io.StringIO()
    email.generator.DecodedGenerator(out).flatten(message)
    print(out.getvalue())
    out = io.StringIO()
    writer = email.generator.Generator(out, mangle_from_=True, maxheaderlen=30)
    message = email.message_from_string("Subject: some words that are longer\n\nFrom here\n")
    writer.flatten(message)
    writer.flatten(message, unixfrom=False, linesep="\r\n")
    print(repr(out.getvalue()))
    binary = io.BytesIO()
    email.generator.BytesGenerator(binary, policy=email.policy.compat32.clone(max_line_length=20)).flatten(message)
    print(binary.getvalue())

texts()
ways()
parts()
