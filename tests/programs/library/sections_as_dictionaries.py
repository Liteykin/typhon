"""What a section of a configuration can do like a dictionary."""
import configparser
from configparser import ConfigParser, RawConfigParser

p = ConfigParser()
p.read_string("""
[DEFAULT]
base = /srv
[one]
a = 1
b = %(base)s/x
[two]
c = 3
""")
one = p["one"]
print(one.pop("a"), one.pop("a", "none"), one.pop("a", None), list(one), one.pop("b"))
try:
    one.pop("a")
except KeyError as error:
    print("KeyError", error)
print(one.setdefault("z", "26"), one.setdefault("z", "27"), dict(one))
one.update({"k": "v", "l": "w"})
one.update([("m", "x")])
print(dict(one), len(one), one.popitem(), dict(one))
two = p["two"]
print(two == p["two"], two != one, "c" in two, two.parser is p, two.name)
try:
    two.clear()
except KeyError as error:
    print("KeyError", error)
print(dict(two), p.sections())
del p["two"]
p["three"] = {"x": "1", "y": "2"}
three = p["three"]
three.update(x="5", q="6")
print(dict(three), p.has_section("two"))
raw = RawConfigParser()
raw.read_dict({"s": {"a": "%(b)s", "b": "2"}})
print(raw["s"].pop("a"), dict(raw["s"]))
print(raw["s"] == {"b": "2"}, raw["s"] == {"b": "3"}, raw["s"] == {"c": "2"}, p["one"] == raw["s"])
