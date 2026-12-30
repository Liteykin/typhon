# Messages without parts.
from builtins.mail import Message
from email.errors import MultipartConversionError
from email.mime.base import MIMEBase

class MIMENonMultipart(MIMEBase):
    __module__ = "email.mime.nonmultipart"

    def attach(self, payload: Message) -> None:
        raise MultipartConversionError("Cannot attach additional subparts to non-multipart/*")
