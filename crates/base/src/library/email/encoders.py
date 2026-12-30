# Gives the body of a message a coding for its way, and says so in the headers.
from builtins.mail import Message, _encode_7or8bit
from base64 import encodebytes as _in_base64
from quopri import encodestring as _in_quoted

def encode_base64(msg: Message) -> None:
    data = msg._data()
    if data is None:
        raise TypeError("expected bytes-like object, not NoneType")
    msg.set_payload(_in_base64(data).decode("ascii"))
    msg["Content-Transfer-Encoding"] = "base64"

def encode_quopri(msg: Message) -> None:
    data = msg._data()
    if data is None:
        raise TypeError("a bytes-like object is required, not 'NoneType'")
    msg.set_payload(_in_quoted(data, quotetabs=True).replace(b" ", b"=20"))
    msg["Content-Transfer-Encoding"] = "quoted-printable"

def encode_7or8bit(msg: Message) -> None:
    _encode_7or8bit(msg)

def encode_noop(msg: Message) -> None:
    pass
