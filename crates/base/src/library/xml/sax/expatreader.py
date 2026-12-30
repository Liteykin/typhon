# Later: ExpatParser.start_element ExpatParser.end_element ExpatParser.start_element_ns ExpatParser.end_element_ns ExpatParser.processing_instruction ExpatParser.character_data ExpatParser.start_namespace_decl ExpatParser.end_namespace_decl ExpatParser.start_doctype_decl ExpatParser.unparsed_entity_decl ExpatParser.notation_decl ExpatParser.external_entity_ref ExpatParser.skipped_entity_handler
# Reads XML for the handlers of a program.
from builtins.expat import _Broken, _Entity, _Reader, _error_text
from builtins.sax_sources import AttributesImpl, AttributesNSImpl, InputSource, Locator, _Stream, _ready
from pyexpat import _expat_error
from typing import Protocol, StrPath, runtime_checkable
from xml.sax._exceptions import SAXException, SAXNotRecognizedException, SAXNotSupportedException, SAXParseException, SAXReaderNotAvailable
from xml.sax.handler import ContentHandler, feature_external_ges, feature_external_pes, feature_namespace_prefixes, feature_namespaces, feature_string_interning, feature_validation, property_interning_dict, property_lexical_handler, property_xml_string
from xml.sax.xmlreader import IncrementalParser

def RefuseLater(allowed: bool, text: str) -> None: ...

version = "2.20"

@runtime_checkable
class _Lexical(Protocol):
    def comment(self, content: str) -> object: ...
    def startDTD(self, name: str, public_id: str | None, system_id: str | None) -> object: ...
    def endDTD(self) -> object: ...
    def startCDATA(self) -> object: ...
    def endCDATA(self) -> object: ...

class ExpatLocator(Locator):
    def __init__(self, parser: ExpatParser) -> None:
        self._ref = parser

    def getColumnNumber(self) -> int | None:
        return self._ref.getColumnNumber()

    def getLineNumber(self) -> int | None:
        return self._ref.getLineNumber()

    def getPublicId(self) -> str | None:
        return self._ref.getPublicId()

    def getSystemId(self) -> str | None:
        return self._ref.getSystemId()

class ExpatParser(IncrementalParser):
    def __init__(self, namespaceHandling: object = 0, bufsize: int = 65516) -> None:
        super().__init__(bufsize)
        self._source = InputSource()
        self._parser: _SaxReader | None = None
        self._namespaces = namespaceHandling
        self._lexical: _Lexical | None = None
        self._lexical_value: object = None
        self._parsing = False
        self._external_ges: object = 0
        self._interning: object = None

    def parse(self, source: StrPath | _Stream | InputSource) -> None:
        ready = _ready(source, "")
        self._source = ready
        try:
            self.reset()
            self._cont_handler.setDocumentLocator(ExpatLocator(self))
            super().parse(ready)
        except BaseException:
            self._close_source()
            raise

    def prepareParser(self, source: InputSource) -> None:
        pass

    def getFeature(self, name: str) -> object:
        if name == feature_namespaces:
            return self._namespaces
        if name == feature_string_interning:
            return self._interning is not None
        if name == feature_external_ges:
            return self._external_ges
        if name in (feature_validation, feature_external_pes, feature_namespace_prefixes):
            return 0
        raise SAXNotRecognizedException(f"Feature '{name}' not recognized")

    def setFeature(self, name: str, state: object) -> None:
        if self._parsing:
            raise SAXNotSupportedException("Cannot set features while parsing")
        is_on = bool(state)
        if name == feature_namespaces:
            self._namespaces = state
        elif name == feature_external_ges:
            self._external_ges = state
        elif name == feature_string_interning:
            if not is_on:
                self._interning = None
            elif self._interning is None:
                names: dict[str, str] = {}
                self._interning = names
        elif name == feature_validation:
            if is_on:
                raise SAXNotSupportedException("expat does not support validation")
        elif name == feature_external_pes:
            if is_on:
                raise SAXNotSupportedException("expat does not read external parameter entities")
        elif name == feature_namespace_prefixes:
            if is_on:
                raise SAXNotSupportedException("expat does not report namespace prefixes")
        else:
            raise SAXNotRecognizedException(f"Feature '{name}' not recognized")

    def getProperty(self, name: str) -> object:
        if name == property_lexical_handler:
            return self._lexical_value
        if name == property_interning_dict:
            return self._interning
        if name == property_xml_string:
            RefuseLater(self._parser is None, "the text that an XML parser is reading")
            raise SAXNotSupportedException("XML string cannot be returned when not parsing")
        raise SAXNotRecognizedException(f"Property '{name}' not recognized")

    def setProperty(self, name: str, value: object) -> None:
        if name == property_lexical_handler:
            self._lexical_value = value
            self._lexical = value if isinstance(value, _Lexical) else None
            RefuseLater(value is None or self._lexical is not None, "a lexical handler that lacks a method")
        elif name == property_interning_dict:
            self._interning = value
        elif name == property_xml_string:
            raise SAXNotSupportedException(f"Property '{name}' cannot be set")
        else:
            raise SAXNotRecognizedException(f"Property '{name}' not recognized")

    def feed(self, data: str | bytes, isFinal: bool = False) -> None:
        if not self._parsing:
            self.reset()
            self._parsing = True
            self._cont_handler.startDocument()
        reader = self._parser
        if reader is None:
            return
        try:
            reader._take(data, isFinal)
        except _Broken as broken:
            problem = _expat_error(reader, broken.code)
            self._err_handler.fatalError(SAXParseException(_error_text(broken.code), problem, self))

    def flush(self) -> None:
        reader = self._parser
        if reader is not None:
            reader._defers = False
            try:
                self.feed(b"")
            finally:
                reader._defers = True

    def _close_source(self) -> None:
        text, data = self._source._characters, self._source._bytes
        if text is not None:
            text.close()
        if data is not None:
            data.close()

    def close(self) -> None:
        if self._parser is None:
            return
        try:
            self.feed(b"", True)
            self._cont_handler.endDocument()
        finally:
            self._parsing = False
            self._parser = None
            self._close_source()

    def reset(self) -> None:
        self._parser = _SaxReader(self, self._source.getEncoding(), " " if bool(self._namespaces) else None)
        self._parsing = False

    def getColumnNumber(self) -> int | None:
        reader = self._parser
        return None if reader is None else reader._where()[1]

    def getLineNumber(self) -> int | None:
        reader = self._parser
        return 1 if reader is None else reader._where()[0]

    def getPublicId(self) -> str | None:
        return self._source.getPublicId()

    def getSystemId(self) -> str | None:
        return self._source.getSystemId()

class _SaxReader(_Reader):
    def __init__(self, owner: ExpatParser, encoding: str | None, between: str | None) -> None:
        super().__init__(encoding, between)
        self._in_lines = True
        self._with_prefixes = True
        self._parameters = 1
        self._owner = owner

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        handler = self._owner._cont_handler
        if self._between is None:
            handler.startElement(name, AttributesImpl(dict(attributes)))
            return True
        values: dict[tuple[str | None, str], str] = {}
        names: dict[tuple[str | None, str], str] = {}
        for key, value in attributes:
            pair = _pair(key)
            parts = key.split()
            values[pair] = value
            names[pair] = f"{parts[2]}:{parts[1]}" if len(parts) == 3 else pair[1]
        handler.startElementNS(_pair(name), None, AttributesNSImpl(values, names))
        return True

    def _closes(self, name: str) -> bool:
        handler = self._owner._cont_handler
        if self._between is None:
            handler.endElement(name)
        else:
            handler.endElementNS(_pair(name), None)
        return True

    def _text(self, text: str) -> bool:
        self._owner._cont_handler.characters(text)
        return True

    def _instruction(self, target: str, text: str) -> bool:
        self._owner._cont_handler.processingInstruction(target, text)
        return True

    def _starts_space(self, prefix: str | None, uri: str | None) -> None:
        self._owner._cont_handler.startPrefixMapping(prefix, uri)

    def _ends_space(self, prefix: str | None) -> None:
        self._owner._cont_handler.endPrefixMapping(prefix)

    def _skips(self, name: str, is_parameter: bool) -> bool:
        self._owner._cont_handler.skippedEntity("%" + name if is_parameter else name)
        return True

    def _comment(self, text: str) -> bool:
        handler = self._owner._lexical
        if handler is not None:
            handler.comment(text)
        return True

    def _starts_cdata(self) -> bool:
        handler = self._owner._lexical
        if handler is not None:
            handler.startCDATA()
        return True

    def _ends_cdata(self) -> bool:
        handler = self._owner._lexical
        if handler is not None:
            handler.endCDATA()
        return True

    def _starts_doctype(self, name: str, system: str | None, public: str | None, has_more: bool) -> bool:
        handler = self._owner._lexical
        if handler is not None:
            handler.startDTD(name, public, system)
        return True

    def _ends_doctype(self) -> bool:
        handler = self._owner._lexical
        if handler is not None:
            handler.endDTD()
        return True

    def _declares_entity(self, entity: _Entity) -> bool:
        notation = entity.notation
        if notation is not None:
            self._owner._dtd_handler.unparsedEntityDecl(entity.name, entity.public, entity.system, notation)
        return True

    def _declares_notation(self, name: str, system: str | None, public: str | None) -> bool:
        self._owner._dtd_handler.notationDecl(name, public, system)
        return True

    def _refers(self, names: str | None, system: str | None, public: str | None) -> int:
        RefuseLater(not bool(self._owner._external_ges), "reading what an XML document refers to")
        return 1

def _pair(name: str) -> tuple[str | None, str]:
    parts = name.split()
    return (None, name) if len(parts) == 1 else (parts[0], parts[1])

def create_parser(namespaceHandling: object = 0, bufsize: int = 65516) -> ExpatParser:
    return ExpatParser(namespaceHandling, bufsize)
