"""Documents that `xml.dom.minidom` reads: every kind of node, its neighbours, names and attributes."""

import io
import os
import tempfile
from collections.abc import Callable
from xml.dom import minidom
from xml.parsers.expat import ExpatError


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", repr(work()))
    except Exception as error:
        print(type(error).__module__, type(error).__name__, error)


TEXT = """<?xml version='1.0' encoding='utf-8' standalone='yes'?><!--top--><!DOCTYPE a PUBLIC 'pp' 'ss' [
<!ELEMENT a (b|c)*><!ATTLIST b id ID #IMPLIED d CDATA 'dd' e (x|y) 'x'><!ENTITY x 'y'><!NOTATION n PUBLIC 'np' 'n'>
<!ENTITY u PUBLIC 'up' 'u' NDATA n><!ENTITY e SYSTEM 'e.xml'>]>
<a xmlns='u' xmlns:p='q' p:z='1' x='2'>t&x;&amp;<b id='i1'/><!--c--><p:c><?p d e?>
<![CDATA[x]]>y</p:c></a><?end x?>"""


def name_of(node: minidom.Node | None) -> str | None:
    return None if node is None else node.nodeName


def walk(node: minidom.Node, depth: int, document: minidom.Document) -> None:
    around = name_of(node.parentNode), name_of(node.previousSibling), name_of(node.nextSibling)
    print(" " * depth, node.nodeType, node.nodeName, repr(node.nodeValue), node.localName, node.prefix, end=" ")
    print(node.namespaceURI, around, node.ownerDocument is document, node.hasChildNodes(), len(node.childNodes))
    attributes = node.attributes
    if attributes is not None:
        for attribute in attributes.values():
            print(" " * depth, "@", attribute.name, attribute.value, attribute.localName, attribute.prefix, end=" ")
            print(attribute.namespaceURI, attribute.specified, attribute.isId, attribute.schemaType, end=" ")
            print(attribute.ownerElement is node, attribute.parentNode is None, attribute.childNodes[0].data, attribute.nodeType)
    for child in node.childNodes:
        walk(child, depth + 1, document)


document = minidom.parseString(TEXT)
walk(document, 0, document)
print(document.version, document.encoding, document.standalone, document.actualEncoding, document.documentURI)
print(document.strictErrorChecking, document.async_, document.implementation is minidom.getDOMImplementation())
doctype = document.doctype
assert doctype is not None
print(doctype.name, doctype.publicId, doctype.systemId, repr(doctype.internalSubset))
for at in range(doctype.entities.length):
    entity = doctype.entities.item(at)
    assert entity is not None
    print(entity.nodeName, entity.nodeType, entity.publicId, entity.systemId, entity.notationName, len(entity.childNodes))
print(len(doctype.notations), doctype.notations["n"].publicId, doctype.entities.getNamedItem("no") is None)
print(document.toxml())
print(document.toprettyxml(indent=" ", newl="\n"))

root = document.documentElement
b = document.getElementsByTagName("b")[0]
print(root.schemaType, b.getAttribute("d") == "", b.hasAttribute("d"), document.getElementById("i1") is None)
show(lambda: root.firstChild.tagName if root.firstChild is not None else "")
show(lambda: b.data)
show(lambda: document.getAttribute("x"))
show(lambda: root.childNodes.item(99))
show(lambda: root.childNodes.length)
show(lambda: root.childNodes[99] is None)
show(lambda: root.getAttribute("no"))
show(lambda: root.getAttributeNS("q", "z"))
show(lambda: (root.hasAttributeNS("q", "z"), root.hasAttribute("p:z"), root.getAttributeNode("no")))
attributes = root.attributes
show(lambda: attributes["no"].value)
show(lambda: (attributes["x"].value, attributes["q", "z"].value, attributes.length, len(attributes)))
show(lambda: (attributes.keys(), list(attributes.keysNS()), attributes.items(), attributes.itemsNS()))
show(lambda: ("x" in attributes, ("q", "z") in attributes, "no" in attributes, attributes.item(99)))
show(lambda: (attributes.get("no"), attributes == root.attributes, attributes == b.attributes))

print([node.tagName for node in document.getElementsByTagName("*")])
print([node.tagName for node in document.getElementsByTagNameNS("*", "c")])
print([node.tagName for node in document.getElementsByTagNameNS("q", "*")])
print([node.tagName for node in root.getElementsByTagNameNS("u", "b")])
print(len(document.getElementsByTagName("zz")), len(document.getElementsByTagName("p:c")))

ids = minidom.parseString(
    "<!DOCTYPE a [<!ELEMENT a (b)><!ELEMENT b EMPTY><!ATTLIST a i ID #REQUIRED n NMTOKENS #IMPLIED "
    "e (x|y) 'x'>]><a i='1' n='q' e='y' z='0'>\n <b/>\n</a>"
)
element = ids.documentElement
for name in "i", "n", "e", "z":
    attribute = element.getAttributeNode(name)
    assert attribute is not None
    print(name, attribute.isId, attribute.schemaType)
print(ids.getElementById("1") is element, ids.getElementById("2") is None, element.schemaType)
print([node.isWhitespaceInElementContent for node in element.childNodes if isinstance(node, minidom.Text)])

for text in (
    "<a>", "", "<a/><b/>", "<a>\n<b></a>", "<a>&x;</a>", "x", "<x:a/>", "<a xmlns:x='q' x:b='1'/>",
    "<a>x<![CDATA[y]]>z<![CDATA[]]><![CDATA[1]]><![CDATA[2]]>&#65;</a>",
    "<!DOCTYPE a [<!ENTITY e SYSTEM 'x'>]><a>&e;</a>", "<!DOCTYPE a SYSTEM 'x'><a>&foo;b</a>",
    "<!DOCTYPE a [<!ENTITY e '<b>1</b>2'>]><a>&e;</a>", "<!DOCTYPE a [ ]><a/>", "<!DOCTYPE a [] ><a/>",
    "<!DOCTYPE a [\n <!-- c --> <?p i?>\n<!ENTITY % p '<!ENTITY z \"1\">'> %p; <!ATTLIST a b CDATA 'x'> ]><a>&z;</a>",
    '<!DOCTYPE a PUBLIC "a  b" "x&#65;"><a/>', "<!DOCTYPE a SYSTEM 'a\"b'><a/>", "<a xml:lang='e'>\r\n\t</a>",
    "<!DOCTYPE a [\r\n<!ENTITY e 'x\ry'>\r]><a>&e;</a>",
):
    show(lambda: minidom.parseString(text).toxml())
    show(lambda: minidom.parseString(text).documentElement.childNodes.length)
mixed = minidom.parseString("<a>x<![CDATA[y]]>z<![CDATA[1]]><![CDATA[2]]>&#65;</a>").documentElement.childNodes
print([node for node in mixed if isinstance(node, minidom.CharacterData)])
print(minidom.parseString("<a>" + "x" * 20000 + "</a>").documentElement.childNodes.length)

latin = "<?xml version='1.0' encoding='latin-1'?><a>\xe9</a>"
print(minidom.parseString(latin.encode("latin-1")).toxml(), minidom.parseString(latin).toxml("latin-1"))
show(lambda: minidom.parseString(b"<a>\xff</a>").toxml())
show(lambda: minidom.parseString("<a>\xe9</a>").toxml("ascii"))
show(lambda: minidom.parseString("<a>\xe9</a>").toxml(encoding="utf-8", standalone=True))
show(lambda: minidom.parseString("<a>\xe9<b/></a>").toprettyxml(encoding="utf-8"))
show(lambda: minidom.parseString("<a>\xe9<b/></a>").toprettyxml("  ", "\n", "ascii"))
show(lambda: minidom.parseString("<a>\xe9<b/></a>").toprettyxml("  ", "\r\n"))
show(lambda: minidom.parseString("<a/>").toxml("nono"))
show(lambda: minidom.parse("nosuch.xml").toxml())
show(lambda: minidom.parse(io.StringIO("<a>\xe9</a>")).toxml())
show(lambda: minidom.parse(io.BytesIO(b"<a>1</a>")).toxml())
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "x.xml")
    with open(path, "w", encoding="utf-8") as file:
        document.writexml(file, "", "  ", "\n", encoding="utf-8")
    again = minidom.parse(path)
    print(again.toxml(), again.encoding)
    with open(path, "rb") as source:
        print(minidom.parse(source).toxml() == again.toxml())
    with open(path) as source_of_text:
        print(minidom.parse(source_of_text).toxml() == again.toxml())
try:
    minidom.parseString("<a>\n <b></a>")
except ExpatError as error:
    print(error, error.lineno, error.offset, error.code)
with minidom.parseString("<a><b/></a>") as closed:
    print(closed.documentElement.tagName)
print(len(closed.childNodes), closed.firstChild is None)
