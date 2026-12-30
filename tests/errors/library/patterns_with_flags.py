"""Patterns of `re` with flags and groups that don't fit."""

import re

flags = re.IGNORECASE
print(re.compile("a", re.I | re.M | re.S | re.X | re.A | re.NOFLAG))
print(re.match("a", "A", re.LOCALE))
print(re.match("(a", "a"))
print(re.match("a", 5))
print(re.match(b"a", "a"))
print(re.sub("a", 5, "a"))
print(re.match("(?P<x>a)", "a").group("y"))
print(re.match("(a)", "a").group(5))
found = re.match("(?P<x>a)(b)?", "a")
if found:
    print(found.group("y"), found.group(3), found["z"], found[5], found.group(1, 7))
