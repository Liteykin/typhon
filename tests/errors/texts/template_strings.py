"""Mistakes with template strings."""

from string.templatelib import Interpolation, Template

template = t"b"
print(template + "a")
template.strings = ()
Interpolation(1, "x").value = 2
print(template[0], len(template))


def shout(text: str) -> str:
    return text.upper()


shout(t"{template}")
