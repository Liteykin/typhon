"""`argparse.FileType`, `MetavarTypeHelpFormatter`, `get_default`, and types that are objects."""

import argparse
import os
import sys
import tempfile
from collections.abc import Callable


class Times:
    def __init__(self, n: int) -> None:
        self.n = n

    def __call__(self, text: str) -> int:
        return int(text) * self.n

    def __repr__(self) -> str:
        return f"Times({self.n})"


def show(convert: Callable[[str], int]) -> None:
    print(hasattr(convert, "__name__"), getattr(convert, "__name__", "none"))
    print(isinstance(convert, Times), convert("4"))
    if isinstance(convert, Times):
        print(type(convert).__name__)
    try:
        print(convert.__name__)
    except AttributeError as e:
        print(e)


def try_out(parser: argparse.ArgumentParser, args: list[str]) -> None:
    try:
        print(parser.parse_args(args))
    except SystemExit as e:
        print("stopped with", e.code)


for convert in list[Callable[[str], int]]([int, len, Times(2)]):
    show(convert)

os.chdir(tempfile.mkdtemp())
with open("in.txt", "w") as f:
    f.write("one\ntwo\n")
p = argparse.ArgumentParser(prog="x", description="reads")
p.add_argument("infile", type=argparse.FileType("r"))
p.add_argument("--out", type=argparse.FileType("w", encoding="utf-8"), default=sys.stdout, metavar="F")
p.add_argument("--raw", type=argparse.FileType("rb"))
p.add_argument("--more", type=argparse.FileType("ab"))
p.add_argument("-n", type=int, default=2, help="n %(default)s %(type)s")
p.add_argument("-t", type=Times(3), default="5", help="t %(default)s %(type)s")
args = p.parse_args(["in.txt", "-n", str(len(sys.argv)), "--raw", "in.txt", "--more", "more.txt"])
assert args.raw is not None and args.more is not None
print(args.infile.read().split(), args.infile.name, args.n, args.t, args.raw.read())
args.infile.close()
args.raw.close()
args.out.write("hello\n")
args.more.write(b"more")
args.more.close()
with open("more.txt") as f:
    print(f.read())
print(argparse.FileType("w", encoding="utf-8"), argparse.FileType(), argparse.FileType("r", 1, errors="ignore"))
print(repr(argparse.FileType("rb")), repr(argparse.FileType("wb", 100)))
print(p.get_default("n"), p.get_default("infile"), p.get_default("zz"), p.get_default("t"))
p.set_defaults(zz=5)
print(p.get_default("zz"))
print(p.parse_args(["-"]).infile is sys.stdin)
try_out(p, ["not-there.txt"])
try_out(p, ["in.txt", "-t", "x"])
try:
    argparse.FileType("r")("not-there.txt")
except argparse.ArgumentTypeError as e:
    print(e)
p.print_help()

q = argparse.ArgumentParser(prog="y", formatter_class=argparse.MetavarTypeHelpFormatter)
q.add_argument("many", type=int, nargs="*")
q.add_argument("-f", "--far", type=float, nargs=2)
q.add_argument("-v", action="store_true")
q.add_argument("--name", type=str, required=True, choices=["a", "b"])
q.print_help()
for kind in range(2):
    r = argparse.ArgumentParser(prog="z", formatter_class=argparse.MetavarTypeHelpFormatter)
    if kind == 0:
        r.add_argument("a", type=Times(4))
    else:
        r.add_argument("b")
    try:
        r.print_help()
    except AttributeError as e:
        print(e)
