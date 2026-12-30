# What can go wrong while XML is read.
from typing import Protocol

class _Locates(Protocol):
    def getColumnNumber(self) -> int | None: ...
    def getLineNumber(self) -> int | None: ...
    def getPublicId(self) -> str | None: ...
    def getSystemId(self) -> str | None: ...

class SAXException(Exception):
    def __init__(self, msg: str, exception: Exception | None = None) -> None:
        super().__init__(msg)
        self._msg = msg
        self._exception = exception

    def getMessage(self) -> str:
        return self._msg

    def getException(self) -> Exception | None:
        return self._exception

    def __str__(self) -> str:
        return self._msg

class SAXParseException(SAXException):
    def __init__(self, msg: str, exception: Exception | None, locator: _Locates) -> None:
        super().__init__(msg, exception)
        self._system = locator.getSystemId()
        self._public = locator.getPublicId()
        self._row = locator.getLineNumber()
        self._column = locator.getColumnNumber()

    def getColumnNumber(self) -> int | None:
        return self._column

    def getLineNumber(self) -> int | None:
        return self._row

    def getPublicId(self) -> str | None:
        return self._public

    def getSystemId(self) -> str | None:
        return self._system

    def __str__(self) -> str:
        system = "<unknown>" if self._system is None else self._system
        row = "?" if self._row is None else str(self._row)
        column = "?" if self._column is None else str(self._column)
        return f"{system}:{row}:{column}: {self._msg}"

class SAXNotRecognizedException(SAXException): pass
class SAXNotSupportedException(SAXException): pass
class SAXReaderNotAvailable(SAXNotSupportedException): pass
