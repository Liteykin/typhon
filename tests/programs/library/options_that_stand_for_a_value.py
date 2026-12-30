"""`argparse` with options that need no argument, because each of them stands for a value."""

import argparse

parser = argparse.ArgumentParser()
parser.add_argument("--fast", dest="mode", action="store_const", const="fast", default="slow")
parser.add_argument("--one", dest="marks", action="append_const", const=1)
parser.add_argument("--two", dest="marks", action="append_const", const=2)
parser.add_argument("-v", action="count", default=0)
parser.add_argument("--color", action=argparse.BooleanOptionalAction)

args = parser.parse_args(["--fast", "--one", "--two", "-vv", "--no-color"])
print(args.mode, args.marks, args.v, args.color)
args = parser.parse_args([])
print(args.mode, args.marks, args.v, args.color)
