"""Parsers and builders of XML trees: files, events, own targets, and the canonical form."""

import io
import os
import tempfile
import xml.etree.ElementTree as ET
from collections.abc import Callable


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", work())
    except ET.ParseError as error:
        print("ParseError", error, error.code, error.position)
    except Exception as error:
        print(type(error).__name__, error)


show(lambda: ET.parse("/nosuch"))
show(lambda: ET.parse(io.StringIO("<a>é</a>")).getroot().text)
show(lambda: ET.parse(io.BytesIO("<a>é</a>".encode())).getroot().text)
show(lambda: ET.parse(io.BytesIO(b"<a>")))
parser = ET.XMLParser()
parser.feed("<a>")
parser.feed("<b/>")
parser.feed(b"</a>")
print(ET.tostring(parser.close()))
show(lambda: parser.close())
show(lambda: parser.feed("x"))
show(lambda: ET.XMLParser().close())
parser = ET.XMLParser()
parser.entity["foo"] = "bar"
parser.feed("<!DOCTYPE a SYSTEM 'x'><a>&foo;</a>")
print(parser.close().text, parser.entity)


class Listener:
    def __init__(self) -> None:
        self.lines: list[str] = []

    def start(self, tag: str, attrib: dict[str, str]) -> None:
        self.lines.append(f"start {tag} {attrib}")

    def end(self, tag: str) -> None:
        self.lines.append(f"end {tag}")

    def data(self, data: str) -> None:
        self.lines.append(f"data {data!r}")

    def comment(self, text: str) -> None:
        self.lines.append(f"comment {text}")

    def pi(self, target: str, data: str) -> None:
        self.lines.append(f"pi {target} {data!r}")

    def start_ns(self, prefix: str, uri: str) -> None:
        self.lines.append(f"start_ns {prefix!r} {uri}")

    def end_ns(self, prefix: str) -> None:
        self.lines.append(f"end_ns {prefix!r}")

    def doctype(self, name: str, pubid: str | None, system: str | None) -> None:
        self.lines.append(f"doctype {name} {pubid} {system}")

    def close(self) -> list[str]:
        return self.lines


class Depth:
    def __init__(self) -> None:
        self.depth = self.most = 0

    def start(self, tag: str, attrib: dict[str, str]) -> None:
        self.depth += 1
        self.most = max(self.most, self.depth)

    def end(self, tag: str) -> None:
        self.depth -= 1

    def close(self) -> int:
        return self.most


listener = ET.XMLParser(target=Listener())
listener.feed("<!DOCTYPE a [<!ENTITY x 'y'>]><a xmlns='u' xmlns:p='q' z='1'>t&amp;&x;u<!--c--><?p d?><?q?><p:b/>\n</a>")
print("\n".join(listener.close()))
listener = ET.XMLParser(target=Listener())
listener.feed("<!DOCTYPE a PUBLIC 'p' 's'><a p='1'/>")
print(listener.close())
depth = ET.XMLParser(target=Depth())
depth.feed("<a><b><c>x</c></b><b/></a>")
print(depth.close() + 1)

puller = ET.XMLPullParser(["start", "end", "comment", "pi"])
puller.feed("<a xmlns='u'>t<b")
print([(event, element.tag) for event, element in puller.read_events()])
puller.feed("/><!--c--><?p?></a>")
puller.close()
print([(event, element.text) for event, element in puller.read_events()])
show(lambda: puller.feed("x"))
print(list(puller.read_events()))
puller = ET.XMLPullParser()
puller.feed("<a><b/></c></a>")
events = puller.read_events()
print(next(events)[1].tag)
show(lambda: next(events))
show(lambda: ET.XMLPullParser(["zz"]))
puller = ET.XMLPullParser(["start"])
puller.feed("<a><b>" + "x" * 100)
puller.feed("<c>")
puller.flush()
print([element.tag for _, element in puller.read_events()])

reader = ET.iterparse(io.BytesIO(b"<a><b>1</b><c/></a>"))
print([(event, element.tag) for event, element in reader], reader.root.tag)
reader = ET.iterparse(io.BytesIO(b"<a><b>1</b>"), ["start"])
names: list[str] = []
try:
    for _, element in reader:
        names.append(element.tag)
except ET.ParseError as error:
    print(names, error)
show(lambda: ET.iterparse("/nosuch"))
show(lambda: ET.iterparse(io.BytesIO(b"<a/>"), ["zz"]))
data = b"<a xmlns='u' xmlns:p='q'><b xmlns=''/><p:c/></a>"
print(dict([node for _, node in ET.iterparse(io.BytesIO(data), events=["start-ns"])]))
total = 0
large = io.BytesIO(b"<all>" + b"".join(b"<item n='%d'>text</item>" % n for n in range(3000)) + b"</all>")
for event, element in ET.iterparse(large, events=("start", "end")):
    if event == "end" and element.tag == "item":
        total += int(element.get("n", "0"))
        element.clear()
print(total)

builder = ET.TreeBuilder()
builder.start("a", {"x": "1"})
builder.data("t")
builder.data("u")
builder.start("b", {})
builder.end("b")
builder.data("v")
print(ET.tostring(builder.close()))
builder.end("a")
print(ET.tostring(builder.close()))
try:
    builder.start("b", {})
except ET.ParseError as error:
    print(error)
builder = ET.TreeBuilder(insert_comments=True, insert_pis=True)
builder.data("lost")
builder.start("a", {})
builder.data("x")
print(ET.tostring(builder.comment("c")))
builder.data("y")
builder.pi("p", "q")
builder.pi("z")
builder.data("z")
builder.end("a")
print(ET.tostring(builder.close()))
builder = ET.TreeBuilder(insert_comments=True)
for step in "1x2p3b4p5w6":
    if step.isdecimal():
        builder.data(step)
    elif step in "xw":
        builder.comment(step)
    elif step == "p":
        builder.pi(step)
    else:
        builder.end(builder.start(step, {}).tag) if step != "b" else builder.start("b", {})
print(ET.tostring(builder.close()))
show(lambda: ET.TreeBuilder().end("a"))
builder = ET.TreeBuilder(element_factory=lambda tag, attrs: ET.Element(tag.upper(), attrs))
parser = ET.XMLParser(target=builder)
parser.feed("<a x='1'>t<!--c--><b/></a>")
print(ET.tostring(parser.close()))
parser = ET.XMLParser(target=ET.TreeBuilder(insert_comments=True))
parser.feed("<!--0--><a>1<!--c-->2</a><!--9-->")
print(ET.tostring(parser.close()))

tree = ET.ElementTree(ET.fromstring("<a>é</a>"))
binary, text = io.BytesIO(), io.StringIO()
tree.write(binary)
tree.write(text, encoding="unicode")
print(binary.getvalue(), text.getvalue())
show(lambda: tree.write(io.BytesIO(), encoding="xyz"))
show(lambda: ET.ElementTree().write(io.BytesIO()))
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "x.xml")
    for encoding, declares in [("unicode", None), ("utf-8", True), ("unicode", True), ("latin-1", None), ("utf-16", None), (None, None)]:
        tree.write(path, encoding=encoding, xml_declaration=declares)
        with open(path, "rb") as file:
            print(encoding, declares, file.read())
        print(ET.ElementTree(file=path).getroot().text, ET.ElementTree().parse(path).tag)
    print([element.tag for _, element in ET.iterparse(path)])

documents = [
    "<a xmlns:p='u' p:z='1' b='2'  a='3'><b xmlns='v'/>\n t <!--c--></a>", "<a> t <b> x </b>\r\n</a>",
    "<a xmlns:p='u' xmlns:q='u'><q:b/><p:c q:x='1' p:y='2'/></a>", "<a xmlns='u'><b xmlns=''><c xmlns='u'/></b></a>",
    "<z:a xmlns:z='u1' xmlns='u0' xmlns:y='u2' b='1' y:a='2' z:c='3'><z:d y:q='1'/><e/></z:a>",
    "<!--1--><?p?><a><!--2-->x<?q  r ?>y</a><!--3--><?z?>", "<a><![CDATA[<&>]]>&#13;\"'</a>", "<a xml:lang='de'/>",
    "<!DOCTYPE a [<!ATTLIST a z CDATA 'd'>]><a b='x'/>", "<a", "<a xml:space='preserve'> t <b xml:space='default'> x </b> y </a>",
    "<a z='&#10;&#9;&#13;&quot;&lt;&gt;&amp;'/>", "<b:a xmlns:a='u' xmlns:b='u'><a:x xmlns:b='v'/></b:a>",
    "<a xmlns:p='u'><b xmlns:p='v'><p:c/></b><p:d/></a>", "<a><c><b xmlns='u'/>x<!--q--><?z?></c>1<b/>2</a>",
]
for document in documents:
    show(lambda: ET.canonicalize(document))
    show(lambda: ET.canonicalize(document, with_comments=True, strip_text=True))
    show(lambda: ET.canonicalize(document, rewrite_prefixes=True, exclude_tags=["c"], exclude_attrs=["b"]))
for document in [
    "<a xmlns:p='u'><b t=' p:x '>p:y</b><c t='p:x'> p:y </c><d>z:q</d></a>", "<a xmlns:p='u'><b t='p:x'>p:y</b><c t='p:x'> p:y </c></a>",
    "<a><b>p:y<!--x--></b></a>", "<a><b/></a>", "<a><b/>t<c/></a>", "<a><b/><!--c-->t<c/></a>", "<a><b><c/></b><b> q </b></a>",
    "<a xmlns:p='u' t='p:x&#10;' v=' q '/>", "<a xmlns='u' t=':x'/>", "<a xmlns:p='u' xmlns:q='v' p:a='1' q:a='2' t='q:z'>p:x</a>",
]:
    for rewrites in (False, True):
        show(lambda: ET.canonicalize(
            document, rewrite_prefixes=rewrites, qname_aware_tags=["b", "c"], qname_aware_attrs=["t"], with_comments=True,
        ))
pieces: list[str] = []
target = ET.C14NWriterTarget(pieces.append)
show(lambda: target.start("{u}a", {}))
target.start_ns("p", "u")
target.start("{u}a", {})
target.pi("t", "d")
target.comment("c")
target.data("x")
target.end("{u}a")
print(pieces)
output = io.StringIO()
ET.canonicalize("<a/>", out=output)
print(output.getvalue(), ET.canonicalize(from_file=io.BytesIO(b"<a>x</a>")))
show(lambda: ET.canonicalize())
show(lambda: ET.canonicalize(from_file="/nosuch"))
