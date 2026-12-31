"""`string.Template` with classes below it, and `string.Formatter` with methods of a program."""
import string
from collections import defaultdict
from collections.abc import Mapping, Sequence
from string import Formatter, Template
from typing import Any


class Percent(Template):
    delimiter = "%"
    idpattern = "[a-z]+_[a-z]+"


class Braces(Template):
    braceidpattern = r"[a-z]+(?:\.[a-z]+)*"


class Exact(Template):
    flags = 0


class Double(Template):
    delimiter = "{{"
    pattern = r"""
    \{\{(?:
    (?P<escaped>\{\{)|
    (?P<named>[_a-z][_a-z0-9]*)\}\}|
    (?P<braced>[_a-z][_a-z0-9]*)\}\}|
    (?P<invalid>)
    )
    """


class Odd(Template):
    pattern = r"(?P<escaped>\$\$)|\$(?P<named>[a-z]+)|(?P<braced>\$\{[a-z]+\})|(?P<invalid>\$\?)|(?P<extra>\$!)"


def templates() -> None:
    print(Template("$who likes ${what}, $$5").substitute(who="tim", what="kung pao"))
    t = Template("$who and $other")
    print(t.safe_substitute({"who": "x"}))
    print(t.safe_substitute({"who": 1}, other=2.5))
    print(t.substitute({"who": 1, "other": 3}, other=[2.5, None]))
    print(t.substitute(defaultdict(lambda: "nobody", who="me")))
    print(t.get_identifiers(), t.is_valid(), t.template)
    try:
        t.substitute(who="a")
    except KeyError as error:
        print("KeyError", error)
    for text in ("a $ b", "one\ntwo $-", "$", "x\n\n$1", "$a $a ${b} $$ ${c"):
        bad = Template(text)
        print(bad.is_valid(), bad.get_identifiers(), bad.safe_substitute())
        try:
            bad.substitute(a=1, b=2)
        except ValueError as error:
            print(error)
    print(Template("$Name $naïve ${ÉTÉ}").safe_substitute(Name=1, na=2))


def below() -> None:
    print(Percent("%% %with_underscore %notunderscored").safe_substitute(with_underscore="yes", notunderscored="no"))
    print(Braces("$a.b ${a.b}").safe_substitute({"a.b": "dotted", "a": "plain"}))
    print(Exact("$who $Who").safe_substitute(who=1, Who=2))
    print(Double("{{name}} is {{{{ {{x").safe_substitute(name="this"))
    odd = Odd("$a ${b} $$ $?")
    print(odd.get_identifiers(), odd.is_valid(), odd.safe_substitute({"a": 1, "${b}": 2}))
    for ask in (Odd("$!").is_valid, Odd("$!").get_identifiers, Odd("$!").substitute, Odd("$!").safe_substitute):
        try:
            print(ask())
        except ValueError as error:
            print(error.args[0])


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = [y, y + 1]


def formats() -> None:
    f = Formatter()
    print(f.format("{0} {1!r:>5} {name:{width}}|", 1, "a", name="z", width=4))
    print(f.format("{} {} {} {:.2f} {!s:>6} {!a}", 1, 2.5, None, 3.14159, True, "é"))
    print(f.format("{0[1]} {0[2]} {d[key]} {p.x} {p.y[1]}", [1, 2, 3], d={"key": "value"}, p=Point(4, 5)))
    print(f.vformat("{} {a}", [1], {"a": 2}), f.vformat("{} {a}", (1,), {"a": 2}))
    print(list(f.parse("a{{b}}c{x!r:>{w}} {} {y.z[0]:}")))
    print(f.get_field("0[1]", ([5, 6],), {}))
    wrong = ("{", "}", "a{b", "{a!", "{a!r", "{a!rx}", "{a:{b}", "{a{b}", "{0} {}", "{} {0}", "{0!x}", "{0.}", "{0[}",
             "{0[1]x}", "{5}", "{name}", "{99999999999999999999}", "{0[]}", "{0:{1:{2:{3}}}}", "{1.nothing}")
    for text in wrong:
        try:
            print(f.format(text, [1, 3], 2, 3, 4))
        except (AttributeError, IndexError, KeyError, ValueError) as error:
            print(type(error).__name__, error)
    try:
        f.vformat("{1}", ["only"], {})
    except IndexError as error:
        print(error)


class Loud(Formatter):
    def get_value(self, key: int | str, args: Sequence[Any], kwargs: Mapping[str, Any]) -> Any:
        if isinstance(key, str):
            return kwargs.get(key, f"<{key}>")
        return super().get_value(key, args, kwargs)

    def check_unused_args(self, used_args: set[int | str], args: Sequence[Any], kwargs: Mapping[str, Any]) -> None:
        unused = [name for name in kwargs if name not in used_args]
        if unused:
            print("unused", unused)

    def format_field(self, value: Any, format_spec: str) -> str:
        if format_spec == "up":
            return str(value).upper()
        return super().format_field(value, format_spec)

    def convert_field(self, value: Any, conversion: str | None) -> Any:
        if conversion == "q":
            return f'"{value}"'
        return super().convert_field(value, conversion)


def own_formats() -> None:
    loud = Loud()
    print(loud.format("{0} {a:up} {missing!q} {b!r}", 1, a="x", b="y", c="z"))
    print(loud.format("{:up}{:>4}", "abc", 1))


templates()
below()
formats()
own_formats()
print(string.capwords("a  bc d"), string.capwords("a-b", "-"))
