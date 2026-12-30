"""Trees of XML without a root, targets that take only a part, searches from the top, and names that nobody declared."""

import io
import os
import tempfile
import warnings
import xml.etree.ElementTree as ET
from collections.abc import Callable


def said(name: str, run: Callable[[], object]) -> None:
    try:
        print(f"{name}: {run()}")
    except (ET.ParseError, ValueError, TypeError, AttributeError) as error:
        print(f"{name}: {type(error).__name__} {error}")


print("== a tree and its root")
tree = ET.ElementTree()
said("find", lambda: tree.find("a"))
said("findtext", lambda: tree.findtext("a"))
said("findall", lambda: tree.findall("a"))
said("iter", lambda: next(tree.iter()))
said("iterfind", lambda: next(tree.iterfind("a")))
said("write", lambda: tree.write(io.BytesIO()))
tree = ET.ElementTree(ET.XML("<a><b>1</b><c x='1'><b>2</b></c></a>"))
print(tree.getroot().tag, [found.text for found in tree.iter("b")])
with warnings.catch_warnings(record=True) as noted:
    warnings.simplefilter("always")
    first = tree.find("/b")
    print(first is not None and first.text, tree.find("/nothing"), len(tree.findall("/c/b")))
    print(tree.findtext("/b"), tree.findtext("/d", "none"), tree.findtext("b", default=None, namespaces={}))
    print([found.text for found in tree.iterfind("/c/b")])
print(len(noted), noted[0].category.__name__, noted[0].message)

print("== written in odd encodings")
with tempfile.TemporaryDirectory() as top:
    path = os.path.join(top, "tree.xml")
    text = ET.Element("t", {"k": "ä<&\"\n"})
    text.text = "x" * 9000 + "€"
    for number in range(3):
        ET.SubElement(text, "n").text = "y" * 5000
    for encoding in ("utf-32", "utf-16", "UTF16", "utf32", "latin-1", "us-ascii", "utf-8"):
        ET.ElementTree(text).write(path, encoding)
        with open(path, "rb") as file:
            data = file.read()
        print(encoding, len(data), data[:12], data[-6:], data.count(b"&#8364;"))
odd = ET.Element("{nowhere")
said("half a name", lambda: ET.tostring(odd))
said("a name without a space", lambda: ET.tostring(ET.XML("<a><b/></a>"), default_namespace="x"))

print("== pulled in parts")
pulls = ET.XMLPullParser(["start", "end", "comment", "pi"])
pulls.feed("<a xmlns='u'><!--c--><?p d?><b/")
pulls.flush()
print([(kind, getattr(found, "text", found)) for kind, found in pulls.read_events()])
pulls.feed("></a>")
print([kind for kind, _ in pulls.read_events()])
pulls.close()
said("fed again", lambda: pulls.feed("<b/>"))
said("flushed again", pulls.flush)
said("closed again", pulls.close)


class Names:
    def __init__(self) -> None:
        self.names: list[str] = []

    def start(self, tag: str, attrs: dict[str, str]) -> None:
        self.names.append(f"{tag} {attrs}")

    def close(self) -> list[str]:
        return self.names


class Everything(Names):
    def end(self, tag: str) -> None:
        self.names.append(f"/{tag}")

    def data(self, data: str) -> None:
        self.names.append(data)

    def comment(self, text: str) -> None:
        self.names.append(f"comment {text}")

    def pi(self, target: str, data: str) -> None:
        self.names.append(f"pi {target} {data}")

    def doctype(self, name: str, pubid: str | None, system: str | None) -> None:
        self.names.append(f"doctype {name} {pubid} {system}")

    def start_ns(self, prefix: str, uri: str) -> None:
        self.names.append(f"start {prefix!r} {uri}")

    def end_ns(self, prefix: str) -> None:
        self.names.append(f"end {prefix!r}")


print("== own targets")
document = """<!DOCTYPE a PUBLIC "p" "s" [<!ENTITY own "1">]>
<a xmlns:n='u' xmlns='v'><!--c--><?p d?><n:b k='1'>t&own;&other;</n:b></a>"""
one = ET.XMLParser(target=Names())
one.feed("<a k='1'><!--c--><?p d?>text<b/></a>")
one.flush()
print(one.close())
other = ET.XMLParser(target=Everything())
other.entity["other"] = "of the program"
other.feed(document)
print(other.close())
unknown = ET.XMLParser(target=Everything())
said("unknown", lambda: unknown.feed(document))
plain = ET.XMLParser()
plain.entity["other"] = "text"
plain.feed(document)
print(ET.tostring(plain.close()))

print("== one form")
said("nothing", lambda: ET.canonicalize())
said("nothing", lambda: ET.canonicalize(out=io.StringIO()))
for document in ("<a><b xmlns='u'><c xmlns=''/></b> <d/></a>", "<n:a xmlns:n='u' k='n:x' n:l=' 1 '> n:y </n:a>"):
    print(ET.canonicalize(document), ET.canonicalize(document, rewrite_prefixes=True, strip_text=True))
    print(ET.canonicalize(document, qname_aware_tags=["{u}a"], qname_aware_attrs=["k"], exclude_tags=["d"]))
pieces: list[str] = []
writer = ET.C14NWriterTarget(pieces.append)
writer.start("a", {"k": "1"})
writer.data("text")
writer.start("b", {})
writer.end("b")
writer.end("a")
print("".join(pieces))
said("no space", lambda: ET.C14NWriterTarget(pieces.append).start("{u}a", {}))


def names_in_order() -> None:
    names = [ET.QName("b"), ET.QName("http://a", "c"), ET.QName("a")]
    print(sorted(names), names[0] <= names[1], names[0] <= "b", names[0] > "a", names[1] > names[0], names[0] >= "c")
    root = ET.fromstring("<a k='1'><b>x</b><c/><d/><e/></a>")
    root.tag = ET.QName("http://a", "top")
    print(
        root.tag, root.get(ET.QName("k")), root.get("none", None), root.get("k", None), root.findtext("b"),
        root.findtext("z"),
    )
    root[::2] = [ET.Element("x"), ET.Element("y")]
    print([one.tag for one in root])
    try:
        root[::2] = [ET.Element("x")]
    except ValueError as error:
        print(error)


names_in_order()
