"""Each flag of `re` with its short and its long name, for patterns that are known before."""

import re

text = "Ab\nab\u00e9 1\n"
print(re.findall("a.", text, re.I | re.S), re.findall("a.", text, re.IGNORECASE | re.DOTALL))
print(re.findall("^a", text, re.M), re.findall("^a", text, re.MULTILINE), re.findall("^a", text, re.NOFLAG))
print(re.findall(r"\w+", text, re.A), re.findall(r"\w+", text, re.ASCII), re.findall(r"\w+", text, re.U | re.UNICODE))
print(re.findall(" a b # both\n", text, re.X), re.findall("a  b", text, re.VERBOSE | re.I))
