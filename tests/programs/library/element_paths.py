"""Paths to XML elements, with conditions, namespaces, and what is wrong with them."""

import xml.etree.ElementPath as by_hand
import xml.etree.ElementTree as ET

root = ET.fromstring(
    "<a><b i='1'><c>x</c></b><b i='2'>y<c>z</c><d/></b><b/><e><b i='1' j='2'><c>x</c><c>w</c></b></e><c>q</c></a>"
)


def shown(elements: list[ET.Element]) -> list[str]:
    return [element.tag + "".join(element.attrib.values()) + (element.text or "") for element in elements]


paths = """b|*|.|./b|b/c|//c|.//c|b//c|.//b[@i]|.//b[@i='1']|.//b[@i!='1']|b[c]|b[c='x']|b[c!='x']|b[1]|b[2]|b[last()]
b[last()-1]|b[last()-9]|b[0]|b[-1]|b/..|.//c/..|.//c/../..|..|b[.='x']|.//c[.='x']|.//c[.!='x']|b/|/b||b[|b[x|b]|b[@i
b[@i=1]|b[@i="2"]|b[last()+1]|b[ c ]|b [c]|b/c[1]|*/c|.//*|.//|b//|//|{u}b|{*}b|{}b|{*}*|{u}*|{}*|p:b|@i|b/@i|b[c]/d
b[@i][c]|b[@i='1'][1]|b[@i][2]|b[c][last()]|b[.='yz']|b[ @i = '1' ]|b/./c|b/*/..|b[c=x]|b[position()=1]|b[text()]|...
b...|b[1.5]|b[@*]|text()|c[.='q']|b['1']|b[*]|b[@{u}i]|b[{u}c]|b[c='x"']|[1]|[@i]|.[1]|./|*[1]|b[1][1]|b[2][1]|b/ c
b!|b!c|'b'|b['|b[c='x]|b[last()- 1]|b[last()--1]|b[last(]|b//..|b//.|b//[1]|.//b/.//c|b/..//c|{a/b}c|{a/b|a}b|b[c]d
*b|b*|b//*[1]|.//c[2]|.//*[@i]/c|.//b[c='w']|.//b[@j='2'][c]|e/b/c[last()]|:|b::c|=|()|b[1]c|b/b/b|b[-0]|b[01]|b[last]"""
for path in paths.replace("\n", "|").split("|"):
    try:
        first, text = root.find(path), root.findtext(path, "none")
        found = shown(root.findall(path))
        print(path, found, None if first is None else first.tag, repr(text), shown(list(root.iterfind(path))) == found)
    except (SyntaxError, KeyError, TypeError) as error:
        print(path, type(error).__name__, error)

tree = ET.ElementTree(root)
print(shown(tree.findall("b")), tree.findtext("c"), tree.getroot() is root, shown(list(tree.iter("c"))))
print(tree.find("zz"), tree.findtext("zz"), tree.findtext("zz", "d"), shown(list(tree.iterfind("c"))))
empty = ET.ElementTree()
try:
    empty.find("a")
except AttributeError as error:
    print(error)

root = ET.fromstring("<a xmlns='u1' xmlns:p='u2'><p:b i='1'/><b p:i='2'/><c><b/></c></a>")
spaces: list[tuple[str, dict[str, str] | None]] = [
    ("b", {}), ("b", {"": "u1"}), ("p:b", {"p": "u2"}), ("q:b", {"p": "u2"}), ("*", {"": "u1"}), (".//{*}b", None),
    ("{u2}*", None), ("b[@p:i]", {"": "u1", "p": "u2"}), ("b[@p:i='2']", {"": "u1", "p": "u2"}), ("c[b]", {"": "u1"}),
    ("c/b", {"": "u1"}), ("{}b", {"": "u1"}), ("b", {"": ""}), ("*[b]", {"": "u1"}), ("p:*", {"p": "u2"}), ("x:b", None),
    ("p:b", {"": "u1", "p": "u2"}), ("{u1}c/{u1}b", None), ("{*}c", {"": "u1"}), ("*[@i]", {"": "u1"}),
]
for path, names in spaces:
    try:
        print(path, [found.tag for found in root.findall(path, names)], repr(root.findtext(path, None, names)))
    except SyntaxError as error:
        print(path, error)

root = ET.fromstring("<a><b/><c/><b/><b/></a>")
for element in root.iterfind("b"):
    root.remove(element)
print([element.tag for element in root])


def by_module() -> None:
    root = ET.fromstring("<a><b>x</b><c/></a>")
    print(
        by_hand.findtext(root, "b"), repr(by_hand.findtext(root, "c")), by_hand.findtext(root, "d", "none"),
        by_hand.find(root, "d"), len(by_hand.findall(root, "*")),
    )


by_module()
