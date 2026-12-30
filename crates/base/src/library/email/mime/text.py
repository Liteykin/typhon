# Messages with a text.
from builtins.mail import Policy
from email.charset import Charset
from email.mime.nonmultipart import MIMENonMultipart

class MIMEText(MIMENonMultipart):
    __module__ = "email.mime.text"

    def __init__(
        self, _text: str, _subtype: str = "plain", _charset: str | Charset | None = None, *,
        policy: Policy | None = None,
    ) -> None:
        name = ("us-ascii" if _text.isascii() else "utf-8") if _charset is None else str(_charset)
        super().__init__("text", _subtype, policy=policy, charset=name)
        self.set_payload(_text, name if _charset is None else _charset)
