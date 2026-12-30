"""Every flag of `re`, together and one by one, and what a match says about its groups."""

import re

text = "One two\nTHREE four"
print(re.findall("^t\\w+", text, re.I | re.M), re.findall("^t\\w+", text, re.IGNORECASE), re.findall("e.t", text, re.S))
print(re.findall(r"""  o \w*   # a word
""", text, re.VERBOSE), re.findall(r"\w+", "aä", re.ASCII), re.findall("a", "aA", re.NOFLAG))
found = re.search(r"(?P<first>\w+) (?P<second>\w+)(x)?", text)
assert found is not None
print(found.group(), found.group(1, 2), found["second"], found.groupdict(), found.groups("-"), found.span("first"))
print(found.start(), found.end(2), found.lastindex, found.lastgroup, found.string == text, found.re.groups, found.pos)
print(re.sub(r"(\w)(\w*)", lambda m: m.group(2) + m[1], "ab cd", count=1), re.subn("a", "b", "aa"), re.split("[ \n]", text, maxsplit=2))
print(re.escape("a.b"), re.fullmatch("a+", "aaa") is not None, [m.start() for m in re.finditer("t", text)])
