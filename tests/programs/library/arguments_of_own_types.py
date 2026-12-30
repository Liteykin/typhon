# `argparse` with `type=` for an enum, a class, a function and a lambda.

import argparse
from enum import Enum


class Color(Enum):
    RED = "red"
    BLUE = "blue"


class Point:
    def __init__(self, text: str) -> None:
        x, y = text.split(",")
        self.x = int(x)
        self.y = int(y)


def pair(text: str) -> tuple[str, int]:
    name, _, count = text.partition("=")
    return name, int(count)


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser("geo", description=__doc__, allow_abbrev=False)
    p.add_argument("color", type=Color, choices=list(Color))
    p.add_argument("at", type=Point)
    p.add_argument("--set", type=pair, action="append", default=[], metavar="K=V")
    p.add_argument("-q", "--quiet", action="store_true", help=argparse.SUPPRESS)
    p.add_argument("--level", type=lambda s: int(s, 0), default=0)
    p.add_argument("files", nargs=argparse.REMAINDER)
    args = p.parse_args(argv)
    print(args.color, args.color is Color.RED, args.at.x + args.at.y, args.set, args.quiet, args.level, args.files)
    for name, count in args.set:
        print(name * count)
    if args.level > 100:
        p.error("the level is too high")
    return 0


print(main(["red", "1,2"]))
print(main(["blue", "3,4", "--set", "a=2", "--set=b=3", "--level", "0x10", "f1", "--x"]))
for bad in (["green", "1,2"], ["red", "1"], ["red", "1,2", "--level", "200"], ["red", "1,2", "--lev", "2"]):
    try:
        main(bad)
    except SystemExit as e:
        print(e.code)
