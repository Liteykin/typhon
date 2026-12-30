# What can go wrong with a message, and what a parser finds wrong with one that it still reads.
class MessageError(Exception):
    __module__ = "email.errors"

class MessageParseError(MessageError):
    __module__ = "email.errors"

class HeaderParseError(MessageParseError):
    __module__ = "email.errors"

class BoundaryError(MessageParseError):
    __module__ = "email.errors"

class MultipartConversionError(MessageError, TypeError):
    __module__ = "email.errors"

class CharsetError(MessageError):
    __module__ = "email.errors"

class HeaderWriteError(MessageError):
    __module__ = "email.errors"

class MessageDefect(ValueError):
    __module__ = "email.errors"

    def __init__(self, line: str | None = None) -> None:
        if line is not None:
            super().__init__(line)
        else:
            super().__init__()
        self.line = line

class NoBoundaryInMultipartDefect(MessageDefect):
    __module__ = "email.errors"

class StartBoundaryNotFoundDefect(MessageDefect):
    __module__ = "email.errors"

class CloseBoundaryNotFoundDefect(MessageDefect):
    __module__ = "email.errors"

class FirstHeaderLineIsContinuationDefect(MessageDefect):
    __module__ = "email.errors"

class MisplacedEnvelopeHeaderDefect(MessageDefect):
    __module__ = "email.errors"

class MissingHeaderBodySeparatorDefect(MessageDefect):
    __module__ = "email.errors"

class MalformedHeaderDefect(MessageDefect):
    __module__ = "email.errors"

class MultipartInvariantViolationDefect(MessageDefect):
    __module__ = "email.errors"

class InvalidMultipartContentTransferEncodingDefect(MessageDefect):
    __module__ = "email.errors"

class UndecodableBytesDefect(MessageDefect):
    __module__ = "email.errors"

class InvalidBase64PaddingDefect(MessageDefect):
    __module__ = "email.errors"

class InvalidBase64CharactersDefect(MessageDefect):
    __module__ = "email.errors"

class InvalidBase64LengthDefect(MessageDefect):
    __module__ = "email.errors"

class HeaderDefect(MessageDefect):
    __module__ = "email.errors"

class InvalidHeaderDefect(HeaderDefect):
    __module__ = "email.errors"

class HeaderMissingRequiredValue(HeaderDefect):
    __module__ = "email.errors"

class ObsoleteHeaderDefect(HeaderDefect):
    __module__ = "email.errors"

class NonASCIILocalPartDefect(HeaderDefect):
    __module__ = "email.errors"

class InvalidDateDefect(HeaderDefect):
    __module__ = "email.errors"

class NonPrintableDefect(HeaderDefect):
    __module__ = "email.errors"

    def __init__(self, non_printables: list[str]) -> None:
        super().__init__(repr(non_printables))
        self.non_printables = non_printables

    def __str__(self) -> str:
        return f"the following ASCII non-printables found in header: {self.non_printables}"
