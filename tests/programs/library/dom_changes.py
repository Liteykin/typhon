"""Documents that a program builds and changes with `xml.dom.minidom`."""

import xml.dom
from collections.abc import Callable
from xml.dom import minidom


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", repr(work()))
    except Exception as error:
        text = str(error)
        print(type(error).__module__, type(error).__name__, text if " at 0x" not in text else "with an address")


class Writer:
    def write(self, text: str) -> None:
        print("W", repr(text))


def names(node: minidom.Node) -> list[str]:
    return [child.nodeName for child in node.childNodes]


doc = minidom.Document()
print(doc.toxml(), len(doc.childNodes), doc.doctype is None, doc.firstChild is None, doc.lastChild is None)
root = doc.createElement("r")
print(doc.appendChild(root) is root)
root.setAttribute("k", "v<>&\"'\n\t\r")
root.setAttribute("a", "1")
root.appendChild(doc.createTextNode("x<>&\"'\r\n\t"))
root.appendChild(doc.createComment("c"))
root.appendChild(doc.createCDATASection("cd"))
root.appendChild(doc.createProcessingInstruction("t", "d"))
inner = doc.createElement("e")
root.appendChild(inner)
root.insertBefore(doc.createTextNode("first"), root.firstChild)
print(doc.toxml())
print(doc.toprettyxml(indent="  "))
print(doc.toprettyxml("", ""))
print(root.toprettyxml())
doc.writexml(Writer(), "i", "a", "n", "utf-8", True)
root.writexml(Writer())
show(lambda: doc.createComment("a--b").toxml())
show(lambda: doc.createCDATASection("a]]>b").toxml())
show(lambda: doc.createTextNode("").toxml())
show(lambda: doc.createElement("a b").toxml())
show(lambda: doc.createProcessingInstruction("a b", "d").toxml())
show(lambda: doc.createProcessingInstruction("a", "d?>").toxml())
show(lambda: doc.createProcessingInstruction("a", "").toxml())

print("attributes")
root.setAttributeNS("u", "p:q", "1")
root.setAttributeNS("u", "s:q", "2")
root.setAttributeNS(None, "zz", "2")
print(root.toxml(), [attribute.name for attribute in root.attributes.values()])
named = doc.createElementNS("u", "p:q")
print(named.tagName, named.localName, named.prefix, named.namespaceURI, named.toxml())
plain = doc.createElement("p:q")
print(plain.tagName, plain.localName, plain.prefix, plain.namespaceURI, plain.attributes.length, plain.hasAttributes())
one = doc.createAttribute("at")
one.value = "v"
print(one.nodeName, one.value, one.nodeValue, one.ownerElement is None, one.specified, one.localName, one.childNodes[0].data, one.isId)
show(lambda: root.setAttributeNode(one) is None)
show(lambda: inner.setAttributeNode(one))
two = doc.createAttribute("at")
two.value = "w"
show(lambda: root.setAttributeNode(two) is one)
print(root.toxml(), root.getAttributeNode("at") is two)
show(lambda: root.removeAttributeNode(one) is one)
show(lambda: root.removeAttributeNode(two) is two)
show(lambda: root.removeAttributeNode(None))
three = doc.createAttributeNS("u", "p:w")
print(three.name, three.localName, three.prefix, three.namespaceURI, repr(three.value))
show(lambda: root.setAttributeNodeNS(three) is None)
three.name = "q:w"
print(three.name, three.localName, three.prefix, root.toxml())
three.prefix = "z"
print(three.name, root.toxml())
try:
    three.prefix = "xmlns"
except xml.dom.NamespaceErr as error:
    print(error, error.code)
root.attributes["direct"] = "s"
root.attributes["k"] = "kk"
print(root.toxml())
del root.attributes["k"]
print(root.toxml(), len(root.attributes))
show(lambda: root.attributes.setNamedItem(inner))
show(lambda: root.removeAttribute("no"))
show(lambda: root.removeAttributeNS("no", "no"))
show(lambda: root.attributes.removeNamedItem("no"))
print(root.attributes.removeNamedItem("a").value, root.hasAttribute("a"))
two.value = "new"
print([node.data for node in two.childNodes], two.hasChildNodes())
two.nodeValue = "nv"
print(two.value)
show(lambda: two.toxml())

print("ids")
root.setAttribute("yy", "ident")
root.setIdAttribute("yy")
print(doc.getElementById("ident") is root, doc.getElementById("no") is None)
show(lambda: root.setIdAttribute("no"))
root.setAttributeNS("u", "p:i", "J")
root.setIdAttributeNS("u", "i")
print(doc.getElementById("J") is root)
show(lambda: root.setIdAttributeNode(doc.createAttribute("x")))
root.removeAttribute("yy")
print(doc.getElementById("ident") is None)

print("children")
root.normalize()
print(names(root), root.childNodes[0].data)
root.appendChild(doc.createTextNode("m1"))
root.appendChild(doc.createTextNode("m2"))
root.appendChild(doc.createTextNode(""))
root.normalize()
print(len(root.childNodes), root.childNodes[-1].data)
x, y, z = doc.createElement("x"), doc.createElement("y"), doc.createElement("z")
x.appendChild(y)
x.appendChild(z)
x.appendChild(y)
print(names(x), y.previousSibling is z, y.nextSibling is None, z.previousSibling is None, z.nextSibling is y)
x.insertBefore(y, z)
print(names(x), y.nextSibling is z, z.previousSibling is y, y.previousSibling is None, z.nextSibling is None)
fragment = doc.createDocumentFragment()
fragment.appendChild(doc.createElement("f1"))
fragment.appendChild(doc.createElement("f2"))
print(fragment.nodeName, fragment.nodeType, names(fragment), x.appendChild(fragment) is fragment, names(fragment))
other = doc.createDocumentFragment()
other.appendChild(doc.createElement("g1"))
x.insertBefore(other, x.firstChild)
print(names(x))
new = doc.createElement("new")
show(lambda: x.replaceChild(new, y) is y)
print(names(x), y.parentNode is None, y.nextSibling is None, y.previousSibling is None, new.nextSibling is z, new.parentNode is x)
show(lambda: x.replaceChild(new, new))
show(lambda: x.replaceChild(y, y))
show(lambda: x.removeChild(y))
show(lambda: x.insertBefore(y, inner))
show(lambda: x.removeChild(new) is new)
show(lambda: doc.appendChild(x))
show(lambda: doc.appendChild(doc.createTextNode("z")))
show(lambda: x.appendChild(doc))
text = doc.createTextNode("t")
show(lambda: text.appendChild(x))
show(lambda: text.insertBefore(x, None))
show(lambda: text.removeChild(x))
show(lambda: text.replaceChild(x, x))
print(len(text.childNodes), text.hasChildNodes(), text.normalize())
show(lambda: doc.removeChild(root) is root)
print(root.parentNode is None, len(doc.childNodes))
show(lambda: doc.removeChild(root))
show(lambda: doc.appendChild(root) is root)

print("copies")
copied = root.cloneNode(True)
print(copied.toxml() == root.toxml(), copied.parentNode is None, copied.ownerDocument is doc)
print(root.cloneNode(False).toxml())
whole = doc.cloneNode(True)
assert isinstance(whole, minidom.Document)
print(whole.toxml() == doc.toxml(), doc.cloneNode(False) is None)
source = minidom.parseString("<!DOCTYPE a [<!ATTLIST b i ID #IMPLIED>]><a><b i='1'>t</b></a>")
b = source.getElementsByTagName("b")[0]
taken = doc.importNode(b, True)
print(taken.ownerDocument is doc, taken.toxml(), taken.parentNode is None, doc.importNode(b, False).toxml())
show(lambda: doc.importNode(source, True))
show(lambda: doc.importNode(source.doctype, True) if source.doctype is not None else None)

print("texts")
words = doc.createTextNode("0123456789")
root.appendChild(words)
print(words.length, len(words), words.substringData(2, 3), repr(words))
for at, count in (20, 1), (-1, 1), (1, -1):
    show(lambda: words.substringData(at, count))
    show(lambda: words.deleteData(at, count))
    show(lambda: words.replaceData(at, count, ""))
show(lambda: words.insertData(99, ""))
words.appendData("ab")
words.insertData(1, "X")
words.deleteData(0, 2)
words.replaceData(0, 2, "YY")
print(words.data, words)
rest = words.splitText(3)
print(words.data, rest.data, rest.previousSibling is words, rest.nextSibling is None)
show(lambda: words.splitText(99))
print(words.wholeText, rest.wholeText)
show(lambda: words.replaceWholeText("new"))
print(rest.parentNode is None, words.data, words.replaceWholeText(""), words.parentNode is None)
alone = doc.createTextNode("x")
print(alone.splitText(0), alone.isWhitespaceInElementContent, repr(alone.wholeText))
comment = doc.createComment("cc")
comment.data = "dd"
comment.nodeValue = "ee"
print(comment.data, comment.toxml(), doc.createComment("0123456789abc"))
order = doc.createProcessingInstruction("t", "d")
order.nodeValue = "z"
order.target = "nn"
print(order.toxml(), order.data, order.target, order.nodeName)

print("data of programs")


class Watcher:
    def handle(self, operation: int, key: str, data: object, source: minidom.Node, target: minidom.Node | None) -> None:
        print("handle", operation, key, data, source.nodeName, None if target is None else target.nodeName)


print(root.getUserData("k"), root.setUserData("k", 1, Watcher()), root.getUserData("k"))
print(root.setUserData("k", 2, Watcher()))
root.cloneNode(False)
doc.importNode(root, False)
print(root.setUserData("k", None, None), root.getUserData("k"))
print(root.isSameNode(root), root.isSupported("core", "2.0"), root.isSupported("xx", None))
doc.renameNode(root, "u", "p:ren")
print(root.tagName, root.localName, root.prefix, root.namespaceURI, root.toxml()[:20])
show(lambda: doc.renameNode(root, "u", "xmlns:q"))
show(lambda: doc.renameNode(words, None, "yy"))
show(lambda: doc.renameNode(b, None, "yy"))
renamed = doc.createAttribute("zz")
root.setAttributeNode(renamed)
doc.renameNode(renamed, None, "yy")
print(list(root.attributes.keys()))

print("kinds of documents")
maker = minidom.getDOMImplementation()
show(lambda: maker.createDocument("u", "p:r", None).toxml())
show(lambda: maker.createDocument(None, None, None).toxml())
show(lambda: maker.createDocument("u", None, None).toxml())
show(lambda: maker.createDocument(None, "p:x", None).toxml())
show(lambda: maker.createDocument("u", "xml:x", None).toxml())
html = maker.createDocumentType("html", "-//W3C", "http://x")
print(html.name, html.publicId, html.systemId, html.ownerDocument is None, html.toxml())
page = maker.createDocument(None, "html", html)
print(page.toxml(), page.doctype is html, html.ownerDocument is page, page.childNodes[0] is html)
show(lambda: maker.createDocument(None, "html", html).toxml())
for public, system in (None, "a'b"), (None, 'a"b'), (None, "a'b\"c"), ("a\"b", "x"), ("p", None), ("a'b", "x"):
    show(lambda: maker.createDocumentType("a:b", public, system).toxml())
print(maker.hasFeature("core", "2.0"), maker.hasFeature("CORE", ""), maker.hasFeature("ls-load", "3.0"))
print(maker.hasFeature("core", "9"), maker.getInterface("core") is maker, maker.getInterface("x") is None)
