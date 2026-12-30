"""Every parser of `email`, with classes of messages and policies of a program, and with bodies left alone."""

import email
import email.policy
import io
from email.feedparser import BytesFeedParser, FeedParser
from email.message import Message
from email.parser import BytesHeaderParser, BytesParser, HeaderParser, Parser

TEXT = """\
From: one@example.com
Subject: parts
Content-Type: multipart/mixed; boundary="=="

before
--==
Content-Type: text/plain

first
--==
Content-Type: application/octet-stream
Content-Transfer-Encoding: base64

AAEC
--==--
after
"""
DATA = TEXT.encode()


class Letter(Message):
    def about(self) -> str:
        return f"{type(self).__name__} about {self['Subject']}"


def show(name: str, message: Message) -> None:
    parts = [f"{type(part).__name__} {part.get_content_type()}" for part in message.walk()]
    print(f"{name}: {message['subject']}, {message.is_multipart()}, {parts}, {len(message.as_string())}")


def tell(name: str, letter: Letter) -> None:
    show(name, letter)
    print(letter.about(), [part.get_payload(decode=True) for part in letter.walk() if not part.is_multipart()])


print("== own classes")
tell("text", Parser(Letter).parsestr(TEXT))
tell("file", Parser(Letter).parse(io.StringIO(TEXT)))
tell("only headers", Parser(Letter).parsestr(TEXT, headersonly=True))
tell("headers", HeaderParser(Letter).parsestr(TEXT))
tell("headers of a file", HeaderParser(Letter).parse(io.StringIO(TEXT)))
tell("bytes", BytesParser(Letter).parsebytes(DATA))
tell("a file of bytes", BytesParser(Letter).parse(io.BytesIO(DATA)))
tell("only headers of bytes", BytesParser(Letter).parsebytes(bytearray(DATA), True))
tell("headers of bytes", BytesHeaderParser(Letter).parsebytes(DATA))
tell("headers of a file of bytes", BytesHeaderParser(Letter).parse(io.BytesIO(DATA)))
feed = FeedParser(Letter)
binary = BytesFeedParser(Letter)
for start in range(0, len(TEXT), 7):
    feed.feed(TEXT[start:start + 7])
    binary.feed(DATA[start:start + 7])
tell("fed", feed.close())
tell("fed with bytes", binary.close())

print("== policies")
old = email.policy.compat32
strict = old.clone(raise_on_defect=True, linesep="\r\n")
show("text", Parser(policy=old).parsestr(TEXT))
show("headers of a file", HeaderParser(policy=old).parse(io.StringIO(TEXT)))
show("bytes", BytesParser(policy=strict).parsebytes(DATA))
show("headers of bytes", BytesHeaderParser(policy=strict).parsebytes(DATA))
show("one call", email.message_from_string(TEXT, policy=strict))
feeds, binaries = FeedParser(policy=old), BytesFeedParser(policy=old)
feeds.feed(TEXT)
binaries.feed(DATA)
show("fed", feeds.close())
show("fed with bytes", binaries.close())
