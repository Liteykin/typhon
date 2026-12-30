"""Options that call a function, collect values, are made alone, and replace each other."""
import sys
from contextlib import redirect_stderr
from optparse import (
    BadOptionError, HelpFormatter, IndentedHelpFormatter, Option, OptionConflictError, OptionError, OptionGroup,
    OptionParser, OptionValueError, SUPPRESS_USAGE, TitledHelpFormatter, Values, check_choice, make_option,
)
from typing import NoReturn

seen: list[str] = []


def note(option: Option, opt: str, value: str | None, parser: OptionParser) -> None:
    seen.append(f"{option} {opt} {value} {len(parser.rargs or [])}")


def double(option: Option, opt: str, value: int, parser: OptionParser) -> None:
    if value < 0:
        raise OptionValueError(f"{opt} wants no {value}")
    seen.append(f"{opt} {value * 2}")


def join(option: Option, opt: str, value: tuple[str, ...], parser: OptionParser) -> None:
    seen.append("+".join(value))


def rest(option: Option, opt: str, value: str | None, parser: OptionParser) -> None:
    if parser.rargs is not None and parser.largs is not None:
        seen.extend(parser.rargs)
        parser.rargs.clear()
        parser.largs.append("taken")


parser = OptionParser(prog="calls", formatter=TitledHelpFormatter(), add_help_option=False)
parser.add_option("-n", "--note", action="callback", callback=note, help="only a function")
parser.add_option("-d", "--double", action="callback", callback=double, type="int", help="with a number", metavar="N")
parser.add_option("-j", action="callback", callback=join, type="string", nargs=2, dest="joined", help="with two texts")
parser.add_option("--rest", action="callback", callback=rest)
parser.add_option("-l", "--list", action="append", type="int", default=[1], help="numbers")
parser.add_option("-w", "--words", action="append", nargs=2)
parser.add_option("-a", action="append_const", const="a", dest="letters")
parser.add_option("-b", action="append_const", const="b", dest="letters")
parser.add_option("-z", type="complex", help="a complex number")
with redirect_stderr(sys.stdout):
    for line in ["-n -d 4 -j x y", "-ab -a -l 2 --list=3 -w 1 2 -w 3 4 -z 1+2j", "z --rest 1 -n 2", "-d -1", "-z x"]:
        seen.clear()
        try:
            options, args = parser.parse_args(line.split())
            print(options.list, options.words, options.letters, options.z, args, seen)
        except SystemExit as end:
            print("exit", end.code)
print(parser.format_help())

# Options that are made before their parser.
small = [make_option("-s", "--size", type="int", dest="size", default=4), Option("-t", dest="title", help="its name")]
parser = OptionParser(SUPPRESS_USAGE, option_list=small, prog="alone")
options, args = parser.parse_args(["-s8", "x"])
print(options.size, options.title, args, options, len(parser.option_list))
print([str(option) for option in parser.option_list], small[0].dest, small[0].type, small[0].default, small[1].default)
print(small[0].takes_value(), small[0].get_opt_string(), small[0].action, small[0].nargs, small[0].help, small[1].help)
parser.print_help()
parser.print_usage()
print(repr(parser.get_usage()), repr(parser.get_version()), parser.get_prog_name())

# Two options with the same name.
parser = OptionParser(conflict_handler="error", prog="twice")
parser.add_option("-x", "--extra", action="store_true")
try:
    parser.add_option("-x", "--extra", "--other", action="store_true")
except OptionConflictError as error:
    print(error, "|", error.msg, "|", error.option_id)
parser.set_conflict_handler("resolve")
parser.add_option("-x", "--other", action="store_true", help="the new one")
print(parser.format_option_help())
print(parser.has_option("-x"), parser.has_option("-y"), parser.get_option("--extra"), parser.get_option("-y"))
parser.remove_option("--extra")
print(parser.has_option("--extra"))
for bad in ["error", "none"]:
    try:
        parser.set_conflict_handler(bad)
        parser.remove_option("--extra")
    except ValueError as error:
        print(error)

# Groups, and defaults that are set later.
parser = OptionParser(prog="groups", description="Some text")
one = parser.add_option_group("One", "The first of them")
two = OptionGroup(parser, "Two")
two.add_option("--in-two", type="float", help="or %default")
one.add_option("--in-one", default="x", help="or %default")
print(parser.add_option_group(two) is two, one.title, one.description, two.get_description())
print(parser.get_option_group("--in-one") is one, parser.get_option_group("-h") is None, len(parser.option_groups))
parser.set_defaults(in_two=2.5)
parser.set_defaults(in_one="y")
parser.set_default("in_one", "z")
two.set_title("Zwei")
two.set_description("The other one")
parser.set_description("Another text")
parser.set_usage("Usage: %prog MORE")
print(parser.format_help())
options, args = parser.parse_args(["a", "--in-two", "3", "b"])
print(options.in_one, options.in_two, args)
parser.disable_interspersed_args()
print(parser.parse_args(["a", "--in-two", "3"])[1])
parser.enable_interspersed_args()
print(parser.parse_args(["a", "--in-two", "3"])[1])
print(parser.get_default_values(), parser.get_default_values() == options, parser.get_default_values().in_one)
parser.destroy()

# A formatter of one's own.
form = IndentedHelpFormatter(indent_increment=4, max_help_position=30, width=60, short_first=0)
form.set_short_opt_delimiter("")
form.set_long_opt_delimiter(" ")
parser = OptionParser(prog="form", formatter=form, version="%prog 2")
parser.add_option("-v", "--very-long-name-of-an-option", metavar="VALUE", help="help that is too long for a single line")
print(parser.format_help())
for wrong in ["x", " "]:
    try:
        form.set_short_opt_delimiter(wrong)
        form.set_long_opt_delimiter("")
    except ValueError as error:
        print(error)


# What nobody can use.
def broken(parser: OptionParser, number: int) -> None:
    if number == 0:
        parser.add_option("x")
    elif number == 1:
        parser.add_option("-xy")
    elif number == 2:
        parser.add_option("---xy")
    elif number == 3:
        parser.add_option("-o", type="choice")
    elif number == 4:
        parser.add_option("-o", type="int", choices=["1"])
    elif number == 5:
        parser.add_option("-o", type="other")
    elif number == 6:
        parser.add_option_group(OptionGroup(OptionParser(), "x"))


for number in range(7):
    try:
        broken(OptionParser(), number)
    except (OptionError, TypeError, ValueError) as error:
        print(type(error).__name__, error)
choice = make_option("-c", choices=["a", "b"])
print(check_choice(choice, "-c", "a"), choice.type, choice.choices, BadOptionError("-x"), BadOptionError("-x").opt_str)
try:
    check_choice(choice, "-c", "x")
except OptionValueError as error:
    print(error, "|", error.msg)
empty = Values()
print(empty, empty == Values(), empty != Values())


class Quiet(OptionParser):
    def error(self, msg: str) -> NoReturn:
        print("only", msg)
        raise SystemExit(7)

    def format_epilog(self, formatter: HelpFormatter) -> str:
        return "the end\n"


quiet = Quiet(prog="quiet")
quiet.add_option("--number", type=int, default=1)
try:
    quiet.parse_args(["--number", "x"])
except SystemExit as end:
    print(end.code)
print(quiet.format_help(), quiet.parse_args([])[0].number)
