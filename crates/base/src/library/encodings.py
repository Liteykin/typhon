# The names of encodings.
import codecs
from encodings.aliases import aliases as _aliases

class CodecRegistryError(LookupError, SystemError):
    pass

def normalize_encoding(encoding: str) -> str:
    return "_".join("".join(c if c.isalnum() or c == "." else " " for c in encoding if c.isascii()).split())

def search_function(encoding: str) -> codecs.CodecInfo | None:
    try:
        return codecs.lookup(encoding)
    except LookupError:
        return None
