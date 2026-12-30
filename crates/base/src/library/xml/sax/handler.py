# The classes that a program fills in to hear what an XML document holds.
from builtins.sax_sources import AttributesImpl, AttributesNSImpl, InputSource, Locator

feature_namespaces = "http://xml.org/sax/features/namespaces"
feature_namespace_prefixes = "http://xml.org/sax/features/namespace-prefixes"
feature_string_interning = "http://xml.org/sax/features/string-interning"
feature_validation = "http://xml.org/sax/features/validation"
feature_external_ges = "http://xml.org/sax/features/external-general-entities"
feature_external_pes = "http://xml.org/sax/features/external-parameter-entities"
all_features = [
    feature_namespaces, feature_namespace_prefixes, feature_string_interning,
    feature_validation, feature_external_ges, feature_external_pes,
]

property_lexical_handler = "http://xml.org/sax/properties/lexical-handler"
property_declaration_handler = "http://xml.org/sax/properties/declaration-handler"
property_dom_node = "http://xml.org/sax/properties/dom-node"
property_xml_string = "http://xml.org/sax/properties/xml-string"
property_encoding = "http://www.python.org/sax/properties/encoding"
property_interning_dict = "http://www.python.org/sax/properties/interning-dict"
all_properties = [
    property_lexical_handler, property_dom_node, property_declaration_handler,
    property_xml_string, property_encoding, property_interning_dict,
]

class ErrorHandler:
    def error(self, exception: Exception) -> None:
        raise exception

    def fatalError(self, exception: Exception) -> None:
        raise exception

    def warning(self, exception: Exception) -> None:
        print(exception)

class ContentHandler:
    def __init__(self) -> None:
        self._locator: Locator | None = None

    def setDocumentLocator(self, locator: Locator) -> None:
        self._locator = locator

    def startDocument(self) -> None: pass
    def endDocument(self) -> None: pass
    def startPrefixMapping(self, prefix: str | None, uri: str | None) -> None: pass
    def endPrefixMapping(self, prefix: str | None) -> None: pass
    def startElement(self, name: str, attrs: AttributesImpl) -> None: pass
    def endElement(self, name: str) -> None: pass

    def startElementNS(
        self, name: tuple[str | None, str], qname: str | None, attrs: AttributesNSImpl,
    ) -> None: pass

    def endElementNS(self, name: tuple[str | None, str], qname: str | None) -> None: pass
    def characters(self, content: str) -> None: pass
    def ignorableWhitespace(self, whitespace: str) -> None: pass
    def processingInstruction(self, target: str, data: str) -> None: pass
    def skippedEntity(self, name: str) -> None: pass

class DTDHandler:
    def notationDecl(self, name: str, publicId: str | None, systemId: str | None) -> None: pass

    def unparsedEntityDecl(
        self, name: str, publicId: str | None, systemId: str | None, ndata: str,
    ) -> None: pass

class EntityResolver:
    def resolveEntity(self, publicId: str | None, systemId: str | None) -> str | InputSource:
        return systemId or ""

class LexicalHandler:
    def comment(self, content: str) -> None: pass
    def startDTD(self, name: str, public_id: str | None, system_id: str | None) -> None: pass
    def endDTD(self) -> None: pass
    def startCDATA(self) -> None: pass
    def endCDATA(self) -> None: pass
