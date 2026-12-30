# Reads XML for a program that wants to hear about each part of a document.
from builtins.sax_sources import InputSource, _Stream
from io import BytesIO, StringIO
from typing import Iterable, StrPath
from xml.sax._exceptions import SAXException, SAXNotRecognizedException, SAXNotSupportedException, SAXParseException, SAXReaderNotAvailable
from xml.sax.expatreader import ExpatParser
from xml.sax.handler import ContentHandler, ErrorHandler
from xml.sax.xmlreader import XMLReader

def RefuseLater(allowed: bool, text: str) -> None: ...

default_parser_list = ["xml.sax.expatreader"]

def make_parser(parser_list: Iterable[str] = ()) -> ExpatParser:
    for name in parser_list:
        if name == "xml.sax.expatreader":
            break
        RefuseLater("." not in name, "an XML parser of another module")
    return ExpatParser()

def parse(
    source: StrPath | _Stream | InputSource, handler: ContentHandler, errorHandler: ErrorHandler = ErrorHandler(),
) -> None:
    parser = ExpatParser()
    parser.setContentHandler(handler)
    parser.setErrorHandler(errorHandler)
    parser.parse(source)

def parseString(
    string: str | bytes | bytearray, handler: ContentHandler, errorHandler: ErrorHandler | None = ErrorHandler(),
) -> None:
    source = InputSource()
    if isinstance(string, str):
        source.setCharacterStream(StringIO(string))
    else:
        source.setByteStream(BytesIO(bytes(string)))
    parser = ExpatParser()
    parser.setContentHandler(handler)
    parser.setErrorHandler(errorHandler or ErrorHandler())
    parser.parse(source)
