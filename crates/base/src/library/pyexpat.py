# Later: expat_CAPI XMLParserType.ElementDeclHandler XMLParserType.ExternalEntityParserCreate XMLParserType.GetInputContext XMLParserType.NotStandaloneHandler XMLParserType.UseForeignDTD XMLParserType.intern
# Reads XML, and calls a function for each part of it.
from builtins.expat import _Broken, _Entity, _Reader, _error_text
from io import BufferedIOBase
from pyexpat.errors import codes as _codes
from pyexpat.model import XML_CTYPE_ANY as _ANY
from typing import Callable, final
def RefuseLater(allowed: bool, text: str) -> None: ...

EXPAT_VERSION = "expat_2.7.4"
version_info = (2, 7, 4)
native_encoding = "UTF-8"
features: list[tuple[str, int]] = [
    ("sizeof(XML_Char)", 1),
    ("sizeof(XML_LChar)", 1),
    ("XML_DTD", 0),
    ("XML_CONTEXT_BYTES", 1024),
    ("XML_NS", 0),
    ("XML_BLAP_MAX_AMP", 100),
    ("XML_BLAP_ACT_THRES", 8388608),
    ("XML_GE", 0),
    ("XML_AT_MAX_AMP", 100),
    ("XML_AT_ACT_THRES", 67108864),
]
XML_PARAM_ENTITY_PARSING_NEVER = 0
XML_PARAM_ENTITY_PARSING_UNLESS_STANDALONE = 1
XML_PARAM_ENTITY_PARSING_ALWAYS = 2

class ExpatError(Exception):
    __module__ = "xml.parsers.expat"

    def __init__(self, message: str = "") -> None:
        super().__init__(message)
        self.code = 0
        self.lineno = 0
        self.offset = 0

error = ExpatError

def ErrorString(code: int, /) -> str | None:
    return _error_text(code) or None

@final
class XMLParserType(_Reader):
    __module__ = "pyexpat"
    __qualname__ = "xmlparser"

    def __init__(self, _encoding: str | None, _between: str | None) -> None:
        super().__init__(_encoding, _between)
        self._in_lines = True
        self._handles_text: Callable[[str], object] | None = None
        self._handles_rest: Callable[[str], object] | None = None
        self.StartElementHandler: Callable[[str, dict[str, str]], object] | None = None
        self.EndElementHandler: Callable[[str], object] | None = None
        self.ProcessingInstructionHandler: Callable[[str, str], object] | None = None
        self.CommentHandler: Callable[[str], object] | None = None
        self.StartCdataSectionHandler: Callable[[], object] | None = None
        self.EndCdataSectionHandler: Callable[[], object] | None = None
        self.StartNamespaceDeclHandler: Callable[[str | None, str | None], object] | None = None
        self.EndNamespaceDeclHandler: Callable[[str | None], object] | None = None
        self.XmlDeclHandler: Callable[[str, str | None, int], object] | None = None
        self.StartDoctypeDeclHandler: Callable[[str, str | None, str | None, int], object] | None = None
        self.EndDoctypeDeclHandler: Callable[[], object] | None = None
        self.EntityDeclHandler: Callable[
            [str, int, str | None, str | None, str | None, str | None, str | None], object
        ] | None = None
        self.UnparsedEntityDeclHandler: Callable[
            [str, str | None, str | None, str | None, str | None], object
        ] | None = None
        self.NotationDeclHandler: Callable[[str, str | None, str | None, str | None], object] | None = None
        self.AttlistDeclHandler: Callable[[str, str, str, str | None, int], object] | None = None
        self.SkippedEntityHandler: Callable[[str, int], object] | None = None
        self.ExternalEntityRefHandler: Callable[
            [str | None, str | None, str | None, str | None], int
        ] | None = None
        self.specified_attributes = False
        self._base: str | None = None
        self._joins = False
        self._size = 8192
        self._used = 0
        self._kept: list[str] = []
        self._is_reading = False
        self._is_started = False

    # Text can wait until something else follows, or until there is too much of it.
    def _flush(self) -> None:
        if self._kept:
            text = "".join(self._kept)
            self._kept.clear()
            self._used = 0
            if self._handles_text is not None:
                self._handles_text(text)

    @property
    def CharacterDataHandler(self) -> Callable[[str], object] | None:
        return self._handles_text

    @CharacterDataHandler.setter
    def CharacterDataHandler(self, value: Callable[[str], object] | None) -> None:
        self._flush()
        self._handles_text = value

    @property
    def DefaultHandler(self) -> Callable[[str], object] | None:
        return None if self._expands else self._handles_rest

    @DefaultHandler.setter
    def DefaultHandler(self, value: Callable[[str], object] | None) -> None:
        self._expands = False
        self._handles_rest = value

    @property
    def DefaultHandlerExpand(self) -> Callable[[str], object] | None:
        return self._handles_rest if self._expands else None

    @DefaultHandlerExpand.setter
    def DefaultHandlerExpand(self, value: Callable[[str], object] | None) -> None:
        self._expands = True
        self._handles_rest = value

    @property
    def buffer_text(self) -> bool:
        return self._joins

    @buffer_text.setter
    def buffer_text(self, value: bool) -> None:
        if not value:
            self._flush()
        self._joins = value

    @property
    def buffer_size(self) -> int:
        return self._size

    @buffer_size.setter
    def buffer_size(self, value: int) -> None:
        if value <= 0:
            raise ValueError("buffer_size must be greater than zero")
        if value > 2147483647:
            raise ValueError("buffer_size must not be greater than 2147483647")
        self._flush()
        self._size = value

    @property
    def buffer_used(self) -> int:
        return self._used

    @property
    def namespace_prefixes(self) -> bool:
        return self._with_prefixes

    @namespace_prefixes.setter
    def namespace_prefixes(self, value: bool) -> None:
        self._with_prefixes = value

    @property
    def ordered_attributes(self) -> bool:
        return False

    @ordered_attributes.setter
    def ordered_attributes(self, value: bool) -> None:
        RefuseLater(not value, "`ordered_attributes` of an XML parser")

    @property
    def ErrorCode(self) -> int:
        return self._error

    @property
    def CurrentLineNumber(self) -> int:
        return self._where()[0]

    @property
    def CurrentColumnNumber(self) -> int:
        return self._where()[1]

    @property
    def CurrentByteIndex(self) -> int:
        return self._where()[2] if self._is_started else -1

    ErrorLineNumber = CurrentLineNumber
    ErrorColumnNumber = CurrentColumnNumber
    ErrorByteIndex = CurrentByteIndex

    def SetBase(self, base: str, /) -> None:
        self._base = base

    def GetBase(self) -> str | None:
        return self._base

    def SetParamEntityParsing(self, flag: int, /) -> int:
        if self._is_started or not 0 <= flag <= 2:
            return int(not self._is_started)
        self._parameters = flag
        return 1

    def GetReparseDeferralEnabled(self) -> bool:
        return self._defers

    def SetReparseDeferralEnabled(self, enabled: bool, /) -> None:
        self._defers = enabled

    def SetBillionLaughsAttackProtectionActivationThreshold(self, threshold: int, /) -> None:
        self._most = self._natural(threshold)

    def SetBillionLaughsAttackProtectionMaximumAmplification(self, max_factor: float, /) -> None:
        self._factor = self._checked_factor(max_factor)

    # The memory that a parser takes has no limit here.
    def SetAllocTrackerActivationThreshold(self, threshold: int, /) -> None:
        self._natural(threshold)

    def SetAllocTrackerMaximumAmplification(self, max_factor: float, /) -> None:
        self._checked_factor(max_factor)

    def _natural(self, number: int) -> int:
        if number < 0:
            raise ValueError("Cannot convert negative int")
        return number

    def _checked_factor(self, factor: float) -> float:
        if not factor >= 1.0:
            raise self._failed(41, "'max_factor' must be at least 1.0")
        return factor

    def _failed(self, code: int, text: str) -> ExpatError:
        line, column, _ = self._where()
        problem = ExpatError(text or f"{_error_text(code)}: line {line}, column {column}")
        problem.code, problem.lineno, problem.offset = code, line, column
        return problem

    def Parse(self, data: str | bytes | bytearray, isfinal: bool = False, /) -> int:
        if self._is_reading:
            raise RuntimeError("cannot call Parse() from within a handler")
        if self._error in (35, 36):
            self._error = 36
            raise self._failed(36, "")
        RefuseLater(self._error == 0, "reading more XML after an error")
        self._is_reading = self._is_started = True
        try:
            if isinstance(data, str):
                self._feed_text(data, isfinal)
            else:
                self._feed_bytes(bytes(data), isfinal)
        except _Broken as broken:
            raise self._failed(broken.code, "") from None
        except Exception:
            # Somebody's function has failed, or the encoding isn't known.
            self._error = 35
            if not self._sources:
                self._event = self._now.at
            self._event_end = 0
            raise
        finally:
            self._is_reading = False
        self._flush()
        if isfinal:
            self._error = 36
        return 1

    def ParseFile(self, file: BufferedIOBase, /) -> int:
        while True:
            data = file.read(2048)
            result = self.Parse(data, not data)
            if not data:
                return result

    def _xml(self, version: str, encoding: str | None, is_alone: int) -> bool:
        call = self.XmlDeclHandler
        if call is None:
            return False
        self._flush()
        call(version, encoding, is_alone)
        return True

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        call = self.StartElementHandler
        if call is None:
            return False
        self._flush()
        call(name, dict(attributes[:specified] if self.specified_attributes else attributes))
        return True

    def _closes(self, name: str) -> bool:
        call = self.EndElementHandler
        if call is None:
            return False
        self._flush()
        call(name)
        return True

    def _text(self, text: str) -> bool:
        call = self._handles_text
        if call is None:
            return False
        if self._joins:
            size = len(text.encode())
            if self._used + size > self._size:
                self._flush()
            if size <= self._size:
                self._kept.append(text)
                self._used += size
                return True
        call(text)
        return True

    def _comment(self, text: str) -> bool:
        call = self.CommentHandler
        if call is None:
            return False
        self._flush()
        call(text)
        return True

    def _instruction(self, target: str, text: str) -> bool:
        call = self.ProcessingInstructionHandler
        if call is None:
            return False
        self._flush()
        call(target, text)
        return True

    def _starts_cdata(self) -> bool:
        call = self.StartCdataSectionHandler
        if call is None:
            return False
        self._flush()
        call()
        return True

    def _ends_cdata(self) -> bool:
        call = self.EndCdataSectionHandler
        if call is None:
            return False
        self._flush()
        call()
        return True

    def _starts_space(self, prefix: str | None, uri: str | None) -> None:
        call = self.StartNamespaceDeclHandler
        if call is not None:
            self._flush()
            call(prefix, uri)

    def _ends_space(self, prefix: str | None) -> None:
        call = self.EndNamespaceDeclHandler
        if call is not None:
            self._flush()
            call(prefix)

    def _starts_doctype(self, name: str, system: str | None, public: str | None, has_more: bool) -> bool:
        call = self.StartDoctypeDeclHandler
        if call is None:
            return False
        self._flush()
        call(name, system, public, int(has_more))
        return True

    def _ends_doctype(self) -> bool:
        call = self.EndDoctypeDeclHandler
        if call is None:
            return False
        self._flush()
        call()
        return True

    def _declares_entity(self, entity: _Entity) -> bool:
        base = self._base
        unparsed = self.UnparsedEntityDeclHandler
        if entity.notation is not None and unparsed is not None:
            self._flush()
            unparsed(entity.name, base, entity.system, entity.public, entity.notation)
            return True
        call = self.EntityDeclHandler
        if call is None:
            return False
        self._flush()
        is_parameter = int(entity.is_parameter)
        call(entity.name, is_parameter, entity.value, base, entity.system, entity.public, entity.notation)
        return True

    def _declares_notation(self, name: str, system: str | None, public: str | None) -> bool:
        call = self.NotationDeclHandler
        if call is None:
            return False
        self._flush()
        call(name, self._base, system, public)
        return True

    def _declares_attribute(
        self, element: str, name: str, kind: str, default: str | None, is_required: bool
    ) -> bool:
        call = self.AttlistDeclHandler
        if call is None:
            return False
        self._flush()
        call(element, name, kind, default, int(is_required))
        return True

    def _skips(self, name: str, is_parameter: bool) -> bool:
        call = self.SkippedEntityHandler
        if call is None:
            return False
        self._flush()
        call(name, int(is_parameter))
        return True

    def _refers(self, names: str | None, system: str | None, public: str | None) -> int:
        call = self.ExternalEntityRefHandler
        if call is None:
            return -1
        RefuseLater(
            names is None or self._between is None and not self._sources,
            "a reference to another file within an entity, or in a document with namespaces",
        )
        self._flush()
        return 1 if call(names, self._base, system, public) else 0

    def _wants(self, declares: str) -> bool:
        if declares == "doctype":
            return self.StartDoctypeDeclHandler is not None
        if declares == "entity":
            return self.EntityDeclHandler is not None
        if declares == "notation":
            return self.NotationDeclHandler is not None
        return declares == "attlist" and self.AttlistDeclHandler is not None

    def _other(self, text: str) -> None:
        call = self._handles_rest
        if call is not None:
            self._flush()
            call(text)

def ParserCreate(
    encoding: str | None = None, namespace_separator: str | None = None, intern: dict[str, str] | None = None
) -> XMLParserType:
    RefuseLater(intern is None, "a dictionary for the names of an XML parser")
    if encoding is not None and "\0" in encoding:
        raise ValueError("embedded null character")
    if namespace_separator is not None and len(namespace_separator) > 1:
        raise ValueError("namespace_separator must be at most one character, omitted, or None")
    return XMLParserType(encoding, namespace_separator)
