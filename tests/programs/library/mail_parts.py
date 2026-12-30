# Messages made of parts: texts, files, pictures, sounds and other messages.
import email
import email.encoders
from collections.abc import Callable
from email.charset import Charset
from email.message import Message
from email.mime.application import MIMEApplication
from email.mime.audio import MIMEAudio
from email.mime.base import MIMEBase
from email.mime.image import MIMEImage
from email.mime.message import MIMEMessage
from email.mime.multipart import MIMEMultipart
from email.mime.nonmultipart import MIMENonMultipart
from email.mime.text import MIMEText
from email.utils import formataddr, formatdate

def attempt(call: Callable[[], object]) -> None:
    try:
        print(repr(call()))
    except (ValueError, TypeError, email.errors.MessageError) as error:
        print(type(error).__name__, error)

def texts() -> None:
    for text in (MIMEText("plain"), MIMEText("grün"), MIMEText("grün", "html", "latin-1"), MIMEText("a", _charset="utf-8")):
        print(text.as_string())
        print(text.get_payload(), text.get_payload(decode=True), text.get_content_charset())
    print(MIMEText("x\n", _charset=Charset("us-ascii")).items())

def letter() -> None:
    message = MIMEMultipart("mixed", boundary="mixed")
    message["Subject"] = "Zahlen für März"
    message["From"] = formataddr(("Ann Example", "ann@example.org"))
    message["To"] = ", ".join(["bo@example.org", formataddr(("Çem", "cem@example.org"))])
    message["Date"] = formatdate(1_700_000_000)
    message.preamble = "This is a message with several parts.\n"
    both = MIMEMultipart("alternative", boundary="both")
    both.attach(MIMEText("Hello,\nhere are the numbers.\n"))
    both.attach(MIMEText("<p>Hello</p>", "html"))
    message.attach(both)
    table = MIMEApplication(b"a,b\n1,2\n", "csv", name="numbers.csv")
    table.add_header("Content-Disposition", "attachment", filename="numbers.csv")
    message.attach(table)
    other = MIMEBase("application", "octet-stream", name="ä.bin")
    other.set_payload(bytes(range(256)))
    email.encoders.encode_base64(other)
    message.attach(other)
    print(message.as_string())
    again = email.message_from_bytes(message.as_bytes())
    for part in again.walk():
        print(part.get_content_type(), part.get_filename(), part.is_multipart())
        if not part.is_multipart():
            print(part.get_payload(decode=True))

def kinds() -> None:
    picture = MIMEImage(b"\x89PNG\r\n\x1a\n" + bytes(20))
    sound = MIMEAudio(b"RIFF\x00\x00\x00\x00WAVEfmt " + bytes(20))
    for part in (picture, sound):
        print(part.items(), part.get_payload())
    print(MIMEImage(b"GIF89a").get_content_type(), MIMEImage(b"\xff\xd8\xff\xe0..JFIF").get_content_type())
    print(MIMEImage(b"?", "x-own", name="n").items(), MIMEAudio(b"?", "x-own", email.encoders.encode_noop).items())
    attempt(lambda: MIMEImage(b"?"))
    attempt(lambda: MIMEAudio(b"?"))
    inner = Message()
    inner["Subject"] = "inside"
    inner.set_payload("text\n")
    outer = MIMEMessage(inner)
    print(outer.as_string(), outer.is_multipart(), outer.get_payload(0)["Subject"])
    attempt(lambda: outer.attach(inner))
    attempt(lambda: MIMENonMultipart("a", "b").attach(inner))
    attempt(lambda: MIMEText("a").attach(inner))
    parts = MIMEMultipart(_subparts=[MIMEText("a"), MIMEText("b")], boundary="B")
    print(len(parts.get_payload()), parts.items())
    print(type(picture).__name__, type(picture).__module__, isinstance(sound, MIMENonMultipart), isinstance(parts, MIMEBase))

def codings() -> None:
    for encode in (
        email.encoders.encode_base64, email.encoders.encode_quopri, email.encoders.encode_7or8bit,
        email.encoders.encode_noop,
    ):
        for data in (b"plain text = 1\n", b"\xc3\xa9 " * 30):
            message = Message()
            message.set_payload(data)
            encode(message)
            print(message.items(), repr(message.get_payload()))
        message = Message()
        attempt(lambda: encode(message))

texts()
letter()
kinds()
codings()
