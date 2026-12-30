"""Patterns that `re` refuses, with the place in the text, and flags."""

import re

re.compile("a{2,1}")
re.compile("a{99999999999}")
re.compile("(?P<a>x)(?P<a>y)")
re.compile(r"\x41(")
re.compile("\x41\u0042\U00000043\t(")
re.compile("(?<=a+)b")
re.compile("(?i:a)(?z)")
re.compile("[b-a]", re.I | re.M | re.S | re.X | re.A)
re.compile("a**", re.DOTALL | re.ASCII | re.VERBOSE)
re.compile("*", re.NOFLAG)
re.compile("+", flags=re.UNICODE)
re.compile("(", 2)
