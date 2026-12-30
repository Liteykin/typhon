# Messages within messages.
from builtins.mail import Message, Policy
from email.mime.nonmultipart import MIMENonMultipart

class MIMEMessage(MIMENonMultipart):
    __module__ = "email.mime.message"

    def __init__(self, _msg: Message, _subtype: str = "rfc822", *, policy: Policy | None = None) -> None:
        super().__init__("message", _subtype, policy=policy)
        self._payload = [_msg]
        self.set_default_type("message/rfc822")
