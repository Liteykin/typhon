# Later: ExpatBuilder ExpatBuilderNS FilterCrutch FilterVisibilityController FragmentBuilder FragmentBuilderNS
# Later: InternalSubsetExtractor Namespaces ParseEscape Rejecter Skipper makeBuilder parseFragment parseFragmentString
# Reads XML into documents.
from builtins.dom import Document, ElementInfo, Options, _Reads, _implementation, _parse_file, _parse_text
from typing import StrPath

EMPTY_NAMESPACE: str | None = None
EMPTY_PREFIX: str | None = None
XMLNS_NAMESPACE = "http://www.w3.org/2000/xmlns/"
TEXT_NODE = 3
CDATA_SECTION_NODE = 4
DOCUMENT_NODE = 9
FILTER_ACCEPT = 1
FILTER_REJECT = 2
FILTER_SKIP = 3
FILTER_INTERRUPT = 4
theDOMImplementation = _implementation

def _with(namespaces: object) -> Options:
    options = Options()
    options.namespaces = bool(namespaces)
    return options

def parse(file: StrPath | _Reads, namespaces: object = True) -> Document:
    return _parse_file(file, _with(namespaces))

def parseString(string: str | bytes, namespaces: object = True) -> Document:
    return _parse_text(string, _with(namespaces))
