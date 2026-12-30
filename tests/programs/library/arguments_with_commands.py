"""`argparse` with commands that have options of their own."""

import argparse
from pathlib import Path

p = argparse.ArgumentParser(prog="calc")
p.add_argument("--debug", action="store_true")
sub = p.add_subparsers(dest="command", required=True, help="what to do")
add = sub.add_parser("add", help="adds two numbers")
add.add_argument("x", type=int)
add.add_argument("y", type=int)
show = sub.add_parser("show", help="shows a file", aliases=["cat"])
show.add_argument("file", type=Path)
show.add_argument("--lines", type=int, default=10)
for argv in (["add", "1", "2"], ["--debug", "show", "a/b.txt", "--lines", "3"], ["cat", "x"]):
    args = p.parse_args(argv)
    if args.command == "add":
        print(args.x + args.y, args.debug)
    else:
        print(args.command, args.file.name, args.lines, args.debug)
for argv in ([], ["mul"], ["add", "1"], ["add", "-h"], ["-h"]):
    try:
        p.parse_args(argv)
    except SystemExit as e:
        print("exit", e.code)
