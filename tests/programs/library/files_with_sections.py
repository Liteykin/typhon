import configparser
import io
import os
import sys
import tempfile
from configparser import BasicInterpolation, ConfigParser, ExtendedInterpolation, RawConfigParser, SectionProxy
from pathlib import Path

TEXT = """
; Settings of a server.
[DEFAULT]
Home = /srv
level = 3

[server]
host = localhost ; this belongs to the value
port: 8080
path = %(home)s/data
debug = Yes
ratio = 0.5
note = first
    second

    third

[client]
name = 100%%
"""


def show(parser: RawConfigParser) -> None:
    for name in parser:
        print(name, {option: parser[name][option] for option in parser[name]})


config = ConfigParser()
config.read_string(TEXT)
print(config.sections(), config.defaults(), len(config), "server" in config, "nope" in config)
show(config)
server = config["server"]
print(server, server.name, len(server), list(server), "HOST" in server, dict(server))
print(server["path"], server.getint("port"), server.getboolean("debug"), server.getfloat("ratio"), server.get("nope"), server.get("nope", "x"))
print(server.getint("nope"), server.getint("nope", 5), server.getboolean("nope", fallback=True), server.get("path", raw=True))
print(config.get("server", "zzz", fallback="none"), config.getint("server", "zzz", fallback=5), config.get("server", "zzz", fallback=None))
print(config.get("server", "path", vars={"home": "/other"}), config.get("server", "path", raw=True), config.getfloat("server", "port"))
print(config.items("server"), config.items("client", raw=True), config.options("client"), sep="\n")
print(config.has_option("client", "home"), config.has_option("client", "host"), config.has_section("DEFAULT"), config.getboolean("server", "debug"))
for name, section in config.items():
    print(name, section, sorted(section.keys()), len(section.values()), [key for key, _ in section.items()])

# Changes, and what gets written.
config["new"] = {"a": "1", "B": "two\nlines"}
config.set("new", "c", "3")
config.add_section("empty")
config["client"]["name"] = "changed"
config["DEFAULT"]["level"] = "4"
print(config.remove_option("server", "note"), config.remove_option("server", "note"), config.remove_section("nope"))
config.write(sys.stdout)
config.write(sys.stdout, space_around_delimiters=False)
del config["new"]
del config["server"]["debug"]
print(config.sections(), config.options("server"), config.pop("client"), config.popitem(), config.sections())
config.read_dict({"numbers": {"one": 1, "half": 0.5}, "empty": {}})
print(dict(config["numbers"]), config.sections())

# Files.
with tempfile.TemporaryDirectory() as folder:
    first, second = os.path.join(folder, "a.ini"), Path(folder) / "b.ini"
    with open(first, "w") as file:
        config.write(file)
    second.write_text("[numbers]\none = 11\n[é]\nü = ö\n", encoding="utf-8")
    again = ConfigParser()
    print([os.path.basename(name) for name in again.read([first, str(second), os.path.join(folder, "nope.ini")], encoding="utf-8")])
    show(again)
    print(again.read(os.path.join(folder, "nope.ini")), len(ConfigParser().read(second, "utf-8")))
    with open(second, encoding="utf-8") as file:
        again.read_file(file)
    again.read_file(["[lines]", "a = b"], source="a list")
    print(again.sections(), again["lines"]["a"])

# Other kinds of parsers.
extended = ConfigParser(interpolation=ExtendedInterpolation())
extended.read_string("[paths]\nhome = /h\ndata = ${home}/d\n[x]\nfile = ${paths:data}/f $$5\nhome = ${paths:home}\n")
show(extended)
raw = RawConfigParser(delimiters=("=>",), comment_prefixes=("//",), inline_comment_prefixes=("//",), strict=False)
raw.read_string("[a]\nx => 1 // one\n// nothing\ny=2 => %(x)s\n[a]\nx => 3")
show(raw)
keeps = ConfigParser(allow_no_value=True, default_section="common", interpolation=BasicInterpolation())
keeps.optionxform = str
keeps.read_string("[common]\nA = 1\n[s]\nKey\nkey = %(A)s\n")
print(keeps.options("s"), keeps["s"]["key"], keeps["s"]["A"])
keeps.write(sys.stdout)


def problem(what: str) -> None:
    parser = ConfigParser()
    parser.read_string(TEXT)
    try:
        match what:
            case "section":
                parser.get("nope", "a")
            case "option":
                parser.get("server", "nope")
            case "key":
                print(parser["server"]["nope"])
            case "key of all":
                print(parser["nope"])
            case "twice":
                parser.add_section("server")
            case "default":
                parser.add_section("DEFAULT")
            case "number":
                parser.getint("server", "host")
            case "bool":
                parser.getboolean("server", "host")
            case "percent":
                parser.set("server", "a", "50%")
            case "write":
                parser.set("server", "a=b", "1")
                parser.write(io.StringIO())
            case "remove":
                del parser["DEFAULT"]
            case _:
                parser.read_string(what)
                print(parser.items("a"))
    except configparser.Error as error:
        print(what.replace("\n", "|"), type(error).__name__, error, repr(error), error.message == str(error))
    except (KeyError, ValueError) as error:
        print(what, type(error).__name__, error)


for what in ["section", "option", "key", "key of all", "twice", "default", "number", "bool", "percent", "write", "remove"]:
    problem(what)
for what in ["a = 1", "[a]\nb\nc", "[a]\nb=1\nB=2", "[a]\n[a]", "[a]\nb=%(c)s", "[a]\nb=%(b)s", "[a]\nb=%c", "[a]\nb=%(c", "[a", *sys.argv[1:]]:
    problem(what)
try:
    ConfigParser().read_string("[a]\nx = 1\nx = 2", source="mine")
except configparser.DuplicateOptionError as error:
    print(error.section, error.option, error.source, error.lineno, error.args)
