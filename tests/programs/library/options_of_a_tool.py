"""Options in the older way, with `optparse`: values with types, defaults, help and errors."""
import sys
from contextlib import redirect_stderr
from optparse import OptionGroup, OptionParser, SUPPRESS_HELP, Values


def make_parser() -> OptionParser:
    parser = OptionParser(
        usage="usage: %prog [options] FILE...",
        version="%prog 1.2",
        prog="tool",
        description="Copies files, and says a lot about it if somebody asks for that, which few people do.",
        epilog="Everything else is a file. See the manual of %prog for more.",
    )
    parser.add_option("-f", "--file", dest="filename", help="write the report to FILE", metavar="FILE")
    parser.add_option("-q", "--quiet", action="store_false", dest="verbose", default=True, help="say nothing")
    parser.add_option("-v", "--verbose", action="store_true", dest="verbose", help="say everything [default: %default]")
    parser.add_option("-n", "--num", type="int", default=3, help="how many times [default: %default]")
    parser.add_option("-r", "--ratio", type="float", default="0.5", help="how much of it")
    parser.add_option("-I", action="append", dest="include", help="one more folder to look into")
    parser.add_option("-p", "--point", type=float, nargs=2, help="where it starts")
    parser.add_option("-m", "--mode", type="choice", choices=["fast", "safe", "both"], default="safe", help="how")
    parser.add_option("--level", action="count", default=0, help=SUPPRESS_HELP)
    group = OptionGroup(parser, "Dangerous options", "Nobody helps you if you use them.")
    group.add_option("--force", action="store_true", help="write over everything that is there, whatever it is")
    group.add_option("-c", action="store_const", const=7, dest="code", help="a number for this")
    parser.add_option_group(group)
    return parser


def show(options: Values, args: list[str]) -> None:
    print(options.filename, options.verbose, options.num, options.ratio, options.include, options.point)
    print(options.mode, options.level, options.force, options.code, args)


parser = make_parser()
for line in [
    "",
    "-f out.txt a b",
    "-fout.txt -q",
    "--file=out.txt --verbose x --num 0x1F",
    "--num=0b101 -r 2 -I a -Ib -I=c",
    "-n 010 --level --level --level rest",
    "-p 1.5 -2 -m fast",
    "--po 1 2 -- -q --file",
    "--force -c -",
    "-qvq a -v b",
    "--ver a",
]:
    print("$", line)
    try:
        options, args = parser.parse_args(line.split())
        show(options, args)
    except SystemExit as end:
        print("exit", end.code)
print(parser.format_help())
parser.print_usage()
parser.print_version()

for line in [
    "-x",
    "--nothing",
    "--num",
    "-p 1",
    "--num x",
    "-n 08",
    "-n 0x",
    "-r one",
    "-m slow",
    "--force=yes",
    "--f",
    "--help",
    "--version",
]:
    print("$", line)
    with redirect_stderr(sys.stdout):
        try:
            options, args = parser.parse_args(line.split())
            show(options, args)
        except SystemExit as end:
            print("exit", end.code)
