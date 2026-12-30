# Messages with parts.
from builtins.mail import Message, Policy, _Value
from collections.abc import Iterable
from email.mime.base import MIMEBase

class MIMEMultipart(MIMEBase):
    __module__ = "email.mime.multipart"

    def __init__(
        self, _subtype: str = "mixed", boundary: str | None = None, _subparts: Iterable[Message] | None = None, *,
        policy: Policy | None = None, **_params: _Value | None,
    ) -> None:
        super().__init__("multipart", _subtype, policy=policy, **_params)
        self._payload = []
        for part in _subparts or []:
            self.attach(part)
        if boundary:
            self.set_boundary(boundary)
