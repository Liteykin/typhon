"""Mistakes in patterns that are written with escapes, in more than one line, or with other letters."""

import re

print(re.findall("\u0061(", "aA"))
print(re.findall("\101(", "aA"))
print(re.findall("ä(", "aA"))
print(re.findall("a\
(", "aA"))
