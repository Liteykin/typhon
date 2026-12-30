"""Documents in pieces with `xml.dom.pulldom`, and the ways to load and find documents."""

import io
import xml.dom
import xml.sax
import xml.sax.handler
from collections.abc import Callable
from xml.dom import domreg, expatbuilder, minicompat, minidom, pulldom, xmlbuilder
from xml.dom.NodeFilter import NodeFilter


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", repr(work()))
    except Exception as error:
        print(type(error).__module__, type(error).__name__, error)


def tell(event: str, node: minidom.Node) -> None:
    print(event, node.nodeName, repr(node.nodeValue), node.namespaceURI, node.prefix, node.localName, end=" ")
    print(None if node.parentNode is None else node.parentNode.nodeName, len(node.childNodes), end=" ")
    attributes = node.attributes
    if attributes is not None:
        for attribute in attributes.values():
            print(attribute.name, attribute.namespaceURI, attribute.prefix, attribute.value, end=" ")
    print()


for text in (
    "<p:a xmlns:p='u' p:x='1' y='2'><q xmlns='v' p:z='3'/><q xmlns:r='u' r:x='1'><p:c/></q><p:d/></p:a>",
    "<a xmlns='u' xmlns:p='u' p:x='1' x='2'><b/><p:b/></a>", "<?t d?><a xml:lang='en'>t<xml:b/></a><?z?>",
    "<!--top--><!DOCTYPE a><a>t<b y='2'>u<c/></b><!--c--><?p d?> <![CDATA[x]]></a><?q e?>",
):
    for event, node in pulldom.parseString(text):
        tell(event, node)

stream = pulldom.parseString("<list><item n='1'>one <b>x</b></item><item n='2'>two</item><other/></list>")
for event, node in stream:
    if event == pulldom.START_ELEMENT and node.tagName == "item":
        stream.expandNode(node)
        print(node.toxml(), node.getAttribute("n"), node.parentNode is None)
    elif event == pulldom.END_ELEMENT:
        print("end", node.tagName, node.toxml())
print(next(stream, None) is None)
stream = pulldom.parseString("<a><b>1</b><c>2</c></a>")
for event, node in stream:
    if event == pulldom.START_ELEMENT:
        stream.expandNode(node)
        print(node.toxml())
        break
print(next(stream, None) is None, stream.getEvent() is None, stream.getEvent() is None)
small = pulldom.parse(io.StringIO("<a>" + "<b>x</b>" * 3 + "</a>"), bufsize=4)
print([(event, node.nodeName, node.nodeValue) for event, node in small])
print([event for event, _ in pulldom.parse(io.BytesIO(b"<a>x</a>"))], pulldom.default_bufsize)
for text in "<a><b></a>", "<a><b/>", "<a>x</a><b/>", "":
    seen: list[str] = []
    try:
        for event, _ in pulldom.parse(io.StringIO(text), None, 3):
            seen.append(event)
    except xml.sax.SAXParseException as error:
        print(error, end=" ")
    print(seen)
show(lambda: pulldom.parse("nosuch"))


class Counter(pulldom.PullDOM):
    def __init__(self) -> None:
        super().__init__()
        self.count = 0

    def startElement(self, name: str, attrs: xml.sax.xmlreader.AttributesImpl) -> None:
        self.count += 1
        super().startElement(name, attrs)


counter = Counter()
xml.sax.parseString(b"<a><b x='1'/></a>", counter)
print(counter.count, counter.document is not None)


def through(text: str, namespaces: int) -> str:
    parser = xml.sax.make_parser()
    builder = pulldom.SAX2DOM()
    parser.setContentHandler(builder)
    parser.setFeature(xml.sax.handler.feature_namespaces, namespaces)
    parser.parse(io.StringIO(text))
    assert builder.document is not None
    return builder.document.toxml()


for text in "<!--c--><a x='1'><b/>t</a><?z?>", "<a xmlns='u'/>", "<a><?p d?>x<b/>y<?q?></a>", "<?q r?><a/>":
    show(lambda: through(text, 0))
    show(lambda: through(text, 1))
show(lambda: pulldom.PullDOM().startElement("a", {}))
by_hand = pulldom.SAX2DOM()
by_hand.startDocument()
by_hand.startElement("a", {"x": "1"})
by_hand.startElement("b", {})
show(lambda: by_hand.document and by_hand.document.toxml())
listener = pulldom.ErrorHandler()
listener.warning("careful")
show(lambda: listener.error(ValueError("x")))

print("builders")
maker = minidom.getDOMImplementation()
show(lambda: maker.createDOMBuilder(2, None))
show(lambda: maker.createDOMBuilder(1, "x"))
show(lambda: maker.createDOMBuilder(5, None))
show(lambda: maker.createDOMWriter())
for name in (
    "namespaces", "namespace_declarations", "validation", "external_parameter_entities", "external_general_entities",
    "external_dtd_subset", "validate_if_schema", "validate", "datatype_normalization", "create_entity_ref_nodes",
    "entities", "whitespace_in_element_content", "cdata_sections", "comments", "charset_overrides_xml_encoding",
    "infoset", "supported_mediatypes_only", "CDATA-Sections", "nono",
):
    builder = maker.createDOMBuilder(maker.MODE_SYNCHRONOUS, None)
    print(name, builder.supportsFeature(name), builder.canSetFeature(name, 1), builder.canSetFeature(name, 0))
    show(lambda: bool(builder.getFeature(name)))
    show(lambda: builder.setFeature(name, 1))
    show(lambda: bool(builder.getFeature(name)))
    show(lambda: builder.setFeature(name, 0))
builder = xmlbuilder.DOMBuilder()
builder.setFeature("comments", 0)
source = maker.createDOMInputSource()
print(source.byteStream is None, source.stringData, source.encoding, source.publicId, source.systemId, source.baseURI)
show(lambda: builder.parse(source))
source.byteStream = io.BytesIO(b"<a>1<!--c--><![CDATA[x]]>2</a>")
show(lambda: builder.parse(source).toxml())
builder.setFeature("cdata_sections", 0)
source.byteStream = io.BytesIO(b"<a>1<!--c--><![CDATA[x]]>2</a>")
show(lambda: [node.data for node in builder.parse(source).documentElement.childNodes])
show(lambda: builder.parseURI("nosuch"))
show(lambda: builder.parseWithContext(source, None, 9))
document = minidom.parseString("<a><b/></a>")
show(lambda: document.saveXML(None))
show(lambda: document.saveXML(document.documentElement))
show(lambda: document.saveXML(minidom.Document()))
show(lambda: document.load("x"))
show(lambda: document.abort())

show(lambda: xml.dom.getDOMImplementation() is maker)
show(lambda: xml.dom.getDOMImplementation("minidom") is maker)
show(lambda: xml.dom.getDOMImplementation(features="core 2.0 xml") is maker)
show(lambda: xml.dom.getDOMImplementation(features=[("core", None)]) is maker)
show(lambda: xml.dom.getDOMImplementation(None, [("zz", "1")]))
show(lambda: xml.dom.getDOMImplementation(features="2.0 core"))
show(lambda: minidom.getDOMImplementation("zz 2.0"))
xml.dom.registerDOMImplementation("own", lambda: maker)
print(xml.dom.getDOMImplementation("own") is maker, list(domreg.registered), domreg.well_known_implementations)
show(lambda: xml.dom.DOMException("a"))
missing = xml.dom.NotFoundErr("a", "b")
print(missing.args, missing.code, xml.dom.NOT_FOUND_ERR, repr(xml.dom.SyntaxErr("q")), xml.dom.SyntaxErr.code)
print(xml.dom.Node.ELEMENT_NODE, xml.dom.Node.NOTATION_NODE, xml.dom.UserDataHandler.NODE_CLONED)
print(xml.dom.XML_NAMESPACE, xml.dom.XMLNS_NAMESPACE, xml.dom.XHTML_NAMESPACE, xml.dom.EMPTY_NAMESPACE)
show(lambda: NodeFilter().acceptNode(document))
print(NodeFilter.SHOW_ALL, NodeFilter.FILTER_SKIP, xmlbuilder.DOMBuilderFilter().acceptNode(document))
nodes = minicompat.NodeList([1, 2])
print(nodes, nodes.length, nodes.item(1), nodes.item(5), nodes.item(-1), nodes + [3])
try:
    nodes.length = 3
except xml.dom.NoModificationAllowedErr as problem:
    print(problem)
print(minidom.TypeInfo("n", "m"), minidom.TypeInfo(None, None))
info = minidom.ElementInfo("x")
print(info.tagName, info.isEmpty(), info.isElementContent(), info.isId("x"), info.getAttributeType("x"))
fixed = minidom.ReadOnlySequentialNamedNodeMap([document.createElement("k")])
print(len(fixed), fixed.length, fixed["k"].nodeName, fixed.getNamedItem("zz") is None, fixed.item(5) is None)
show(lambda: fixed["zz"].nodeName)
show(lambda: fixed.setNamedItem(None))
show(lambda: fixed.removeNamedItem("k"))
print(expatbuilder.parseString("<x:a/>", False).toxml(), expatbuilder.parse(io.StringIO("<a/>")).toxml())
