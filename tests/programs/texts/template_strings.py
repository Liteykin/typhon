"""Template strings keep their pieces and values apart, for a function that puts them together."""

import html
import sys
from string.templatelib import Interpolation, Template, convert


def to_html(template: Template) -> str:
    out: list[str] = []
    for part in template:
        if isinstance(part, str):
            out.append(part)
        else:
            out.append(html.escape(format(convert(part.value, part.conversion), part.format_spec)))
    return "".join(out)


def plain(template: Template) -> str:
    text = ""
    for part in template:
        match part:
            case str() as piece:
                text += piece.lower()
            case Interpolation(value, _, conversion, format_spec):
                text += format(convert(value, conversion), format_spec)
    return text


def loud(n: int) -> int:
    print("loud", n)
    return n


n = len(sys.argv) + 2
name = "Bobby <b>" + "!" * n
hello = t"n is {n!r:>5} and {n+1} {n = } {n=:>4} {name!s:{n}} {{}} { name }"
print(hello)
print(hello.strings, hello.values)
for part in hello.interpolations:
    print(part.value, part.expression, part.conversion, part.format_spec)

print(to_html(t"<p title={name!r}>{name:>{loud(20)}}</p> <i>{loud(1) + loud(2):03}</i> {1.5:.2f}"))
print(plain(t"Hello {name} AND {n * 2:5}" t" OR {n!r}"))
print(t"", t"text".strings, t"{n}".strings, rt"\n{n}".strings, TR"\d".strings)
print(t"""two
lines {
    n
}""".strings)
both = t"a{1}" + t"b{2}c"
print(both, len(both.interpolations))
print(Template("a", "b", Interpolation(3), Interpolation("4", "x", "r", "2"), "c"))
print(list(t"{n}{name}"), t"{n!a}".interpolations[0].conversion)
print(convert("é", "a"), convert("é", "r"), convert("é", "s"), convert(n, None))
one = t"x"
print(one == one, one == t"x", isinstance(one, Template))
for wrong in ("q", "", "rr"):
    try:
        print(Interpolation(n, "n", wrong))  # type: ignore[arg-type]
    except ValueError as error:
        print(error)
    try:
        print(convert(n, wrong))  # type: ignore[arg-type]
    except ValueError as error:
        print(error)
