"""Flags of `re` that aren't supported."""

import re

print(re.compile("a", re.NOFLAG).findall("aAa"), re.compile("a", re.I | re.M).findall("aAa"))
print(re.compile("a", re.DEBUG))
