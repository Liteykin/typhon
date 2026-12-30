# Messages with bytes for some program.
from builtins.mail import Message, Policy, _Value
from collections.abc import Callable
from email.encoders import encode_base64
from email.mime.nonmultipart import MIMENonMultipart

class MIMEApplication(MIMENonMultipart):
    __module__ = "email.mime.application"

    def __init__(
        self, _data: bytes | bytearray, _subtype: str = "octet-stream",
        _encoder: Callable[[Message], object] = encode_base64, *,
        policy: Policy | None = None, **_params: _Value | None,
    ) -> None:
        super().__init__("application", _subtype, policy=policy, **_params)
        self.set_payload(bytes(_data))
        _encoder(self)
