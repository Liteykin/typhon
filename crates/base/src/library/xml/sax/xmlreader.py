# What reads XML for a handler.
from builtins.sax_sources import AttributesImpl, AttributesNSImpl, InputSource, Locator, _Stream, _ready
from typing import StrPath
from xml.sax._exceptions import SAXNotRecognizedException, SAXNotSupportedException
from xml.sax.handler import ContentHandler, DTDHandler, EntityResolver, ErrorHandler

class XMLReader:
    def __init__(self) -> None:
        self._cont_handler = ContentHandler()
        self._dtd_handler = DTDHandler()
        self._ent_handler = EntityResolver()
        self._err_handler = ErrorHandler()

    def parse(self, source: StrPath | _Stream | InputSource) -> None:
        raise NotImplementedError("This method must be implemented!")

    def getContentHandler(self) -> ContentHandler:
        return self._cont_handler

    def setContentHandler(self, handler: ContentHandler) -> None:
        self._cont_handler = handler

    def getDTDHandler(self) -> DTDHandler:
        return self._dtd_handler

    def setDTDHandler(self, handler: DTDHandler) -> None:
        self._dtd_handler = handler

    def getEntityResolver(self) -> EntityResolver:
        return self._ent_handler

    def setEntityResolver(self, resolver: EntityResolver) -> None:
        self._ent_handler = resolver

    def getErrorHandler(self) -> ErrorHandler:
        return self._err_handler

    def setErrorHandler(self, handler: ErrorHandler) -> None:
        self._err_handler = handler

    def setLocale(self, locale: str) -> None:
        raise SAXNotSupportedException("Locale support not implemented")

    def getFeature(self, name: str) -> object:
        raise SAXNotRecognizedException(f"Feature '{name}' not recognized")

    def setFeature(self, name: str, state: object) -> None:
        raise SAXNotRecognizedException(f"Feature '{name}' not recognized")

    def getProperty(self, name: str) -> object:
        raise SAXNotRecognizedException(f"Property '{name}' not recognized")

    def setProperty(self, name: str, value: object) -> None:
        raise SAXNotRecognizedException(f"Property '{name}' not recognized")

class IncrementalParser(XMLReader):
    def __init__(self, bufsize: int = 65536) -> None:
        super().__init__()
        self._bufsize = bufsize

    def parse(self, source: StrPath | _Stream | InputSource) -> None:
        ready = _ready(source, "")
        self.prepareParser(ready)
        stream = ready._characters or ready._bytes
        if stream is not None:
            while data := stream.read(self._bufsize):
                self.feed(data)
        self.close()

    def feed(self, data: str | bytes) -> None:
        raise NotImplementedError("This method must be implemented!")

    def prepareParser(self, source: InputSource) -> None:
        raise NotImplementedError("prepareParser must be overridden!")

    def close(self) -> None:
        raise NotImplementedError("This method must be implemented!")

    def reset(self) -> None:
        raise NotImplementedError("This method must be implemented!")
