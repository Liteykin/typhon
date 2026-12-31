"""Files in other files of XML, and paths as functions."""

import os
import sys
import tempfile
import xml.etree.ElementTree as ET
from xml.etree import ElementInclude, ElementPath

XI = 'xmlns:xi="http://www.w3.org/2001/XInclude"'
FILES = {
    "main.xml": f'<a {XI}>1<xi:include href="b.xml"/>2<xi:include href="t.txt" parse="text"/>3</a>',
    "b.xml": f'<b {XI}><xi:include href="t.txt" parse="text"/><c/><xi:include href="t.txt" parse="text"/>.</b>',
    "t.txt": "text & more",
    "loop.xml": f'<a {XI}><xi:include href="loop.xml"/></a>',
    "wrong.xml": f'<a {XI}><xi:include href="t.txt" parse="other"/></a>',
    "fallback.xml": f"<a {XI}><b><xi:fallback/></b></a>",
    "lost.xml": f'<a {XI}><xi:include href="nothing.xml"/></a>',
    "n1.xml": f'<a {XI}><xi:include href="n2.xml"/></a>',
    "n2.xml": f'<b {XI}><xi:include href="n3.xml"/></b>',
    "n3.xml": "<c/>",
}


def load(href: str, parse: str, encoding: str | None = None) -> ET.Element | str | None:
    if href not in FILES:
        return None
    return ET.fromstring(FILES[href]) if parse == "xml" else FILES[href]


for name in FILES:
    if name == "t.txt":
        continue
    tree = ET.fromstring(FILES[name])
    try:
        ElementInclude.include(tree, load)
        print(name, ET.tostring(tree, "unicode"))
    except SyntaxError as error:
        print(name, type(error).__name__, error)
for depth in (0, 1, 2, None, -1):
    tree = ET.fromstring(FILES["n1.xml"])
    try:
        ElementInclude.include(tree, loader=load, max_depth=depth)
        print(depth, ET.tostring(tree, "unicode"))
    except (SyntaxError, ValueError) as error:
        print(depth, type(error).__name__, error)

with tempfile.TemporaryDirectory() as folder:
    for name, text in FILES.items():
        with open(os.path.join(folder, name), "w", encoding="utf-8") as file:
            file.write(text)
    # A base with the letter of a drive would be an address of another kind.
    before = os.getcwd()
    os.chdir(folder)
    document = ET.parse("main.xml")
    ElementInclude.include(document, base_url="./main.xml")
    document.write(sys.stdout, encoding="unicode")
    print()
    print(ElementInclude.default_loader("t.txt", "text"))
    os.chdir(before)
print(ElementInclude.XINCLUDE_INCLUDE, ElementInclude.DEFAULT_MAX_INCLUSION_DEPTH)

root = ET.fromstring("<a><b><c/></b><b x='1'>t</b></a>")
print([element.tag for element in ElementPath.findall(root, "b/c")], ElementPath.findtext(root, "b[@x]"))
first = ElementPath.find(root, "b[2]")
print(first is root[1], ElementPath.find(root, "z"), len(list(ElementPath.iterfind(root, ".//*"))))
print(list(ElementPath.xpath_tokenizer("a:b[@c='d e']//*[last()-1] / {u}e", {"a": "x"})))
