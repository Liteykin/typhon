# Messages with a picture.
from builtins.mail import Message, Policy, _Value
from collections.abc import Callable
from email.encoders import encode_base64
from email.mime.nonmultipart import MIMENonMultipart

# How pictures of each kind start.
_STARTS = [
    (b"\xff\xd8\xff\xdb", "jpeg"), (b"\x89PNG\r\n\x1a\n", "png"), (b"GIF87a", "gif"), (b"GIF89a", "gif"),
    (b"MM", "tiff"), (b"II", "tiff"), (b"\x01\xda", "rgb"), (b"\x59\xa6\x6a\x95", "rast"), (b"#define ", "xbm"),
    (b"BM", "bmp"), (b"\x76\x2f\x31\x01", "exr"),
]
_PORTABLE = {"1": "pbm", "2": "pgm", "3": "ppm", "4": "pbm", "5": "pgm", "6": "ppm"}

def _kind_of(data: bytes) -> str:
    if data[6:10] in (b"JFIF", b"Exif"):
        return "jpeg"
    for start, kind in _STARTS:
        if data.startswith(start):
            return kind
    if data.startswith(b"RIFF") and data[8:12] == b"WEBP":
        return "webp"
    if data.startswith(b"P") and data[2:3] in (b" ", b"\t", b"\n", b"\r"):
        return _PORTABLE.get(data[1:2].decode("latin-1"), "")
    return ""

class MIMEImage(MIMENonMultipart):
    __module__ = "email.mime.image"

    def __init__(
        self, _imagedata: bytes | bytearray, _subtype: str | None = None,
        _encoder: Callable[[Message], object] = encode_base64, *,
        policy: Policy | None = None, **_params: _Value | None,
    ) -> None:
        kind = _subtype or _kind_of(bytes(_imagedata))
        if not kind:
            raise TypeError("Could not guess image MIME subtype")
        super().__init__("image", kind, policy=policy, **_params)
        self.set_payload(bytes(_imagedata))
        _encoder(self)
