# Messages with a sound.
from builtins.mail import Message, Policy, _Value
from collections.abc import Callable
from email.encoders import encode_base64
from email.mime.nonmultipart import MIMENonMultipart

# The kind of a sound by how it starts.
def _kind_of(data: bytes) -> str:
    match data[:4]:
        case b"FORM" if data[8:12] in (b"AIFF", b"AIFC"):
            return "x-aiff"
        case b"RIFF" if data[8:16] == b"WAVEfmt ":
            return "x-wav"
        case b".snd":
            return "basic"
    return ""

class MIMEAudio(MIMENonMultipart):
    __module__ = "email.mime.audio"

    def __init__(
        self, _audiodata: bytes | bytearray, _subtype: str | None = None,
        _encoder: Callable[[Message], object] = encode_base64, *,
        policy: Policy | None = None, **_params: _Value | None,
    ) -> None:
        kind = _subtype or _kind_of(bytes(_audiodata))
        if not kind:
            raise TypeError("Could not find audio MIME subtype")
        super().__init__("audio", kind, policy=policy, **_params)
        self.set_payload(bytes(_audiodata))
        _encoder(self)
