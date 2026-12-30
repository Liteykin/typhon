# Goes through the parts of messages.
from builtins.mail import Message
from collections.abc import Iterator

def walk(self: Message) -> Iterator[Message]:
    return self.walk()

def body_line_iterator(msg: Message, decode: bool = False) -> Iterator[str]:
    for part in msg.walk():
        payload = part.get_payload(decode=decode)
        if isinstance(payload, str):
            start = 0
            while start < len(payload):
                end = payload.find("\n", start) + 1 or len(payload)
                yield payload[start:end]
                start = end

def typed_subpart_iterator(msg: Message, maintype: str = "text", subtype: str | None = None) -> Iterator[Message]:
    for part in msg.walk():
        if part.get_content_maintype() == maintype and subtype in (None, part.get_content_subtype()):
            yield part
