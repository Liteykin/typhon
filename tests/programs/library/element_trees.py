"""Trees of XML elements: building, changing, searching, reading and writing them."""

import copy
import io
import xml.etree.ElementTree as ET
from collections.abc import Callable


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", work())
    except ET.ParseError as error:
        print("ParseError", error, error.code, error.position)
    except Exception as error:
        print(type(error).__name__, error)


def tags(elements: list[ET.Element]) -> list[str]:
    return [element.tag for element in elements]


def fill(element: ET.Element) -> None:
    element.text, element.tail = "text", "tail"


root = ET.fromstring("<a x='1'>t<b/>u<c k='v'>w</c><b>2</b></a>")
show(lambda: root[5])
show(lambda: root[-1].text)
show(lambda: root.__setitem__(5, ET.Element("z")))
show(lambda: root.__delitem__(5))
root.insert(-1, ET.Element("i"))
root.insert(100, ET.Element("j"))
root.insert(-100, ET.Element("k"))
print(ET.tostring(root), len(root), tags(root[1:3]))
root[1:3] = [ET.Element("s1"), ET.Element("s2"), ET.Element("s3")]
print(ET.tostring(root))
del root[::2]
print(ET.tostring(root))
show(lambda: root.__setitem__(slice(0, 4, 2), [ET.Element("q")]))
root[0:0] = [ET.Element("first")]
root[-1] = ET.Element("last")
print(tags(root[:]), tags(root[::-1]), tags(root[-2:]), tags(root[5:]))
del root[-1]
del root[1:]
print(tags(list(root)))

element = ET.Element("a", {"x": "1"}, y="2")
print(element.attrib, element.keys(), element.items(), element.get("x"), element.get("q"), element.get("q", "d"))
element.set("z", "3")
own = {"m": "1"}
other = ET.Element("a", own)
own["n"] = "2"
print(element.attrib, other.attrib, element == other, element == element)
child = ET.SubElement(other, "b", {"k": "v"}, l="w")
print(ET.tostring(other), child in list(other), other.find("b") is child)
fill(other)
print(ET.tostring(other))
other.clear()
print(ET.tostring(other), other.attrib, other.text, other.tail, len(other))
other.extend(ET.Element(name) for name in "xyz")
other.remove(other[1])
print(ET.tostring(other), tags(list(other.iter())))
try:
    other.remove(child)
except ValueError as error:
    print(str(error).split(" at ")[0])
print(ET.iselement(other), ET.iselement(5), repr(other)[:16], ET.Element("a").makeelement("q", {"x": "1"}).attrib)

root = ET.fromstring("<a>1<b>2<c>3</c>4</b>5<!-- x -->6<?p q?><d/>7</a>")
print(list(root.itertext()), tags(list(root.iter())), tags(list(root.iter("c"))), tags(list(root.iter("*"))))
shallow, deep = copy.copy(root), copy.deepcopy(root)
print(shallow is root, shallow[0] is root[0], deep[0] is root[0], ET.tostring(deep) == ET.tostring(root))
seen: list[str] = []
for part in root:
    seen.append(part.tag)
    root.remove(part)
print(seen, tags(list(root)))
root = ET.fromstring("<a><b/><c/><d/></a>")
seen = []
for part in root.iter():
    seen.append(part.tag)
    if part.tag == "b":
        part.append(ET.Element("n"))
print(seen)

root = ET.fromstring(
    "<a xmlns='u1' xmlns:p='u2' p:x='1' y='2'><p:b>&lt;&amp;&gt;\"'</p:b><c z='&quot;&lt;&#10;&#9;&#13;&gt;&amp;&apos;'/></a>"
)
print(root.tag, root.attrib)
print(ET.tostring(root), ET.tostring(root, encoding="unicode"), sep="\n")
print(ET.tostring(root, "utf-8"), ET.tostring(root, "latin-1"), sep="\n")
show(lambda: ET.tostring(root, default_namespace="u1"))
show(lambda: ET.tostring(ET.fromstring("<a xmlns='u1'><b/></a>"), "unicode", default_namespace="u1"))
show(lambda: ET.tostring(root, "unicode", short_empty_elements=False))
show(lambda: ET.tostring(root, "unicode", xml_declaration=True))
show(lambda: ET.tostring(root, "utf-8", xml_declaration=True))
show(lambda: ET.tostring(root, "US-ASCII", xml_declaration=False))
page = ET.fromstring(
    "<html><head><script>a&lt;b</script><br/><p a='&lt;&gt;&quot;'>x&lt;y</p><BR/><style>a&gt;</style></head></html>"
)
show(lambda: ET.tostring(page, method="html"))
show(lambda: ET.tostring(page, method="text"))
show(lambda: ET.tostring(page, "unicode", method="zz"))
show(lambda: ET.tostring(page, "xyz"))
ET.register_namespace("q", "u2")
print(ET.tostring(root))
show(lambda: ET.register_namespace("ns1", "x"))
ET.register_namespace("w", "u2")
print(ET.tostring(root, "unicode"))
comment, note, short = ET.Comment("a<b--"), ET.ProcessingInstruction("t", "x>"), ET.PI("only")
print(ET.tostring(comment), ET.tostring(note), ET.tostring(short), comment.text, note.text, short.text)
element = ET.Element("a")
element.text, element.tail = "é\u20ac", "T"
element.append(comment)
print(ET.tostring(element), ET.tostring(element, "latin-1"), ET.tostring(element, "utf-16"))
print(ET.tostringlist(element), ET.tostringlist(element, "unicode"), ET.tostringlist(element, "utf-8"))
ET.dump(element)
ET.dump(ET.ElementTree(element))
large = ET.Element("a")
for number in range(1500):
    ET.SubElement(large, "b", {"x": str(number)}).text = "é" * (number % 7)
print([len(piece) for piece in ET.tostringlist(large)], [len(piece) for piece in ET.tostringlist(large, "utf-16")])
large.text = "x" * 20000
print([len(piece) for piece in ET.tostringlist(large, "utf-8")][:4], len(ET.tostringlist(large, "unicode")))

name = ET.QName("u", "l")
print(name, repr(name), name.text, name == "{u}l", name == ET.QName("{u}l"), hash(name) == hash("{u}l"))
print(name < ET.QName("v"), name < "{v}", ET.QName("x").text, name >= name)
element = ET.Element(name, {name.text: "1"})
element.set(name, "2")
print(element.tag, element.get(name), ET.tostring(element), len(list(element.iter(name))))

tree = ET.fromstring("<a><b><c/>t<d/></b><e/> <f>q</f></a>")
ET.indent(tree)
print(ET.tostring(tree, "unicode"))
tree = ET.fromstring("<a><b><c/></b></a>")
ET.indent(ET.ElementTree(tree), "--", level=1)
print(ET.tostring(tree, "unicode"))
show(lambda: ET.indent(tree, level=-1))

for text in [
    "", "<a>", "<a></b>", "<a/><b/>", "<a>&foo;</a>", "<!DOCTYPE a SYSTEM 'x'><a>&foo;</a>", "x", "<a x='1' x='2'/>",
    "<a>\n  <b>\n</a>", "<a b></a>", "<p:a/>", "<a>x<!--c-->y</a>", "<a xml:lang='de' xml:space='preserve'/>",
    "<html xmlns='http://www.w3.org/1999/xhtml'><br/></html>", "<a>&#1;</a>", "<a>]]></a>", "<a>\r\n\r</a>",
    "<a x=' \n\t '/>", "\ufeff<a/>", " <?xml version='1.0'?><a/>", "<?xml version='1.0' encoding='latin-1'?><a>é</a>",
    "<a:b xmlns:a=''/>", "<a xmlns:xml='x'/>",
]:
    show(lambda: ET.tostring(ET.fromstring(text), "unicode"))
show(lambda: ET.fromstring(b"\xff"))
show(lambda: ET.fromstring("<?xml version='1.0' encoding='cp1252'?><a>\x80</a>".encode("latin-1")).text)
show(lambda: ET.fromstring(b"<?xml version='1.0' encoding='xyz'?><a>x</a>").text)
show(lambda: ET.fromstring(b"<a>\xe9</a>", ET.XMLParser(encoding="iso-8859-1")).text)
whole, named = ET.XMLID("<a id='x'><b id='y'/><c/></a>")
print(whole.tag, {key: value.tag for key, value in named.items()})
print(ET.tostring(ET.fromstringlist(["<a>", "<b/>", "</a>"])), ET.XML("<a>x</a>").text)
