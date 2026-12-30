# What an XML reader and its handlers exchange.
import os
from io import BufferedReader, TextIOWrapper, open
from typing import Protocol, StrPath
from urllib.parse import urljoin

def RefuseLater(allowed: bool, text: str) -> None: ...

class _Stream(Protocol):
    def read(self, size: int = -1, /) -> str | bytes: ...
    def close(self) -> object: ...

class Locator:
    __module__ = "xml.sax.xmlreader"

    def getColumnNumber(self) -> int | None:
        return -1

    def getLineNumber(self) -> int | None:
        return -1

    def getPublicId(self) -> str | None:
        return None

    def getSystemId(self) -> str | None:
        return None

class InputSource:
    __module__ = "xml.sax.xmlreader"

    def __init__(self, system_id: str | None = None) -> None:
        self._system = system_id
        self._public: str | None = None
        self._encoding: str | None = None
        self._bytes: _Stream | None = None
        self._characters: _Stream | None = None

    def setPublicId(self, public_id: str | None) -> None:
        self._public = public_id

    def getPublicId(self) -> str | None:
        return self._public

    def setSystemId(self, system_id: str | None) -> None:
        self._system = system_id

    def getSystemId(self) -> str | None:
        return self._system

    def setEncoding(self, encoding: str | None) -> None:
        self._encoding = encoding

    def getEncoding(self) -> str | None:
        return self._encoding

    def setByteStream(self, bytefile: _Stream | None) -> None:
        self._bytes = bytefile

    def getByteStream(self) -> _Stream | None:
        return self._bytes

    def setCharacterStream(self, charfile: _Stream | None) -> None:
        self._characters = charfile

    def getCharacterStream(self) -> _Stream | None:
        return self._characters

# Something that can be read, whatever a program has given.
def _ready(source: StrPath | _Stream | InputSource, base: str) -> InputSource:
    if isinstance(source, InputSource):
        ready = source
    elif isinstance(source, str):
        ready = InputSource(source)
    else:
        ready = InputSource()
        if isinstance(source.read(0), str):
            ready._characters = source
        else:
            ready._bytes = source
        ready._system = _name_of(source)
    if ready._characters is None and ready._bytes is None:
        name = ready._system
        if name is None:
            raise TypeError("join() argument must be str, bytes, or os.PathLike object, not 'NoneType'")
        path = os.path.join(os.path.dirname(os.path.normpath(base)), name)
        if os.path.isfile(path):
            ready._system = path
            ready._bytes = open(path, "rb")
        else:
            address = urljoin(base, name)
            RefuseLater(":" not in address, "XML from an address")
            raise ValueError(f"unknown url type: {address!r}")
    return ready

def _name_of(stream: object) -> str | None:
    if isinstance(stream, (BufferedReader, TextIOWrapper)):
        return stream.name if isinstance(stream.name, str) else None
    return None

class AttributesImpl:
    __module__ = "xml.sax.xmlreader"

    def __init__(self, attrs: dict[str, str]) -> None:
        self._attrs = attrs

    def getLength(self) -> int:
        return len(self._attrs)

    def getType(self, name: str) -> str:
        return "CDATA"

    def getValue(self, name: str) -> str:
        return self._attrs[name]

    def getValueByQName(self, name: str) -> str:
        return self._attrs[name]

    def getNameByQName(self, name: str) -> str:
        if name not in self._attrs:
            raise KeyError(name)
        return name

    def getQNameByName(self, name: str) -> str:
        return self.getNameByQName(name)

    def getNames(self) -> list[str]:
        return list(self._attrs)

    def getQNames(self) -> list[str]:
        return list(self._attrs)

    def __len__(self) -> int:
        return len(self._attrs)

    def __getitem__(self, name: str) -> str:
        return self._attrs[name]

    def __contains__(self, name: str) -> bool:
        return name in self._attrs

    def keys(self) -> list[str]:
        return list(self._attrs)

    def get(self, name: str) -> str | None:
        return self._attrs.get(name)

    def get(self, name: str, alternative: str) -> str:
        return self._attrs.get(name, alternative)

    def get(self, name: str, alternative: str | None) -> str | None:
        return self._attrs[name] if name in self._attrs else alternative

    def copy(self) -> AttributesImpl:
        return AttributesImpl(self._attrs)

    def items(self) -> list[tuple[str, str]]:
        return list(self._attrs.items())

    def values(self) -> list[str]:
        return list(self._attrs.values())

    def _dict(self) -> dict[str, str]:
        return self._attrs.copy()

class AttributesNSImpl:
    __module__ = "xml.sax.xmlreader"

    def __init__(
        self, attrs: dict[tuple[str | None, str], str], qnames: dict[tuple[str | None, str], str],
    ) -> None:
        self._attrs = attrs
        self._qnames = qnames

    def getLength(self) -> int:
        return len(self._attrs)

    def getType(self, name: tuple[str | None, str]) -> str:
        return "CDATA"

    def getValue(self, name: tuple[str | None, str]) -> str:
        return self._attrs[name]

    def getValueByQName(self, name: str) -> str:
        return self._attrs[self.getNameByQName(name)]

    def getNameByQName(self, name: str) -> tuple[str | None, str]:
        for key, known in self._qnames.items():
            if known == name:
                return key
        raise KeyError(name)

    def getQNameByName(self, name: tuple[str | None, str]) -> str:
        return self._qnames[name]

    def getNames(self) -> list[tuple[str | None, str]]:
        return list(self._attrs)

    def getQNames(self) -> list[str]:
        return list(self._qnames.values())

    def __len__(self) -> int:
        return len(self._attrs)

    def __getitem__(self, name: tuple[str | None, str]) -> str:
        return self._attrs[name]

    def __contains__(self, name: tuple[str | None, str]) -> bool:
        return name in self._attrs

    def keys(self) -> list[tuple[str | None, str]]:
        return list(self._attrs)

    def get(self, name: tuple[str | None, str]) -> str | None:
        return self._attrs.get(name)

    def get(self, name: tuple[str | None, str], alternative: str) -> str:
        return self._attrs.get(name, alternative)

    def get(self, name: tuple[str | None, str], alternative: str | None) -> str | None:
        return self._attrs[name] if name in self._attrs else alternative

    def copy(self) -> AttributesNSImpl:
        return AttributesNSImpl(self._attrs, self._qnames)

    def items(self) -> list[tuple[tuple[str | None, str], str]]:
        return list(self._attrs.items())

    def values(self) -> list[str]:
        return list(self._attrs.values())

    def _dict(self) -> dict[tuple[str | None, str], str]:
        return self._attrs.copy()
