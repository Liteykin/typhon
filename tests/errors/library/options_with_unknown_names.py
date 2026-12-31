"""What `optparse` can't do yet, or never does."""
from optparse import Option, OptionParser, Values


def add(parser: OptionParser, name: str, kind: str, count: int) -> None:
    parser.add_option(name)
    parser.add_option("-a", dest=name)
    parser.add_option("-b", type=kind)
    parser.add_option("-c", action=name)
    parser.set_default(name, 1)
    parser.add_option("")


def call(option: Option, opt: str, value: str | None, parser: OptionParser, more: int) -> None:
    print(more)


class Own(Option):
    pass


parser = OptionParser()
add(parser, "-x", "int", 2)
parser.add_option("-d", action="callback", callback=call, callback_args=(1,))
parser.add_option("-e", type="int", default=1)
options, args = parser.parse_args([])
print(options.missing, options.e + "x")
options.ensure_value("e", 1)
print(parser.defaults, Values())
