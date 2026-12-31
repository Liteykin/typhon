"""Attributes of the library that have another value in Python, or a different one on each system."""
import getpass
from string import Template


class Dotted(Template):
    pattern = r"\$(?:(?P<escaped>\$)|(?P<named>[a-z.]+)|\{(?P<braced>[a-z.]+)\}|(?P<invalid>))"


print(Dotted("$a.b").safe_substitute({"a.b": 1}))
print(Template.pattern)
print(Dotted.pattern, Dotted("$a").flags)
print(getpass.getpass.__name__)
