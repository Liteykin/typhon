# What all messages with a certain kind of body share.
from builtins.mail import Message, Policy, _Value, compat32

class MIMEBase(Message):
    __module__ = "email.mime.base"

    def __init__(
        self, _maintype: str, _subtype: str, *, policy: Policy | None = None, **_params: _Value | None,
    ) -> None:
        super().__init__(policy or compat32)
        self.add_header("Content-Type", f"{_maintype}/{_subtype}", **_params)
        self["MIME-Version"] = "1.0"
