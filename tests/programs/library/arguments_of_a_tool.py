"""`argparse` for a tool of ordinary size: its options, its help and its complaints."""

import argparse
import sys


def build() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="tool", description="Does things to files.", epilog="That is all.")
    p.add_argument("path", help="the file to read")
    p.add_argument("extra", nargs="*", help="more files")
    p.add_argument("-n", "--count", type=int, default=3, help="how often (default: %(default)s)")
    p.add_argument("-v", "--verbose", action="count", default=0)
    p.add_argument("--mode", choices=["fast", "slow"], default="fast", help="which way")
    p.add_argument("--ratio", type=float)
    p.add_argument("--tag", action="append", help="can be there several times")
    p.add_argument("--no-color", dest="color", action="store_false")
    p.add_argument("-o", "--output", metavar="FILE", help="where to write; standard output otherwise")
    p.add_argument("--version", action="version", version="%(prog)s 1.2")
    return p


for argv in (["a.txt"], ["a.txt", "b", "c", "-n", "5", "-vv", "--mode=slow", "--ratio", "0.5"],
             ["x", "--tag", "a", "--tag=b", "--no-color", "-oout.txt"], ["-n7", "x"], ["--", "-x"]):
    args = build().parse_args(argv)
    print(args.path, args.extra, args.count + 1, args.verbose, args.mode, args.ratio, args.tag, args.color, args.output)
    print(args)
for argv in (
    [],
    ["x", "-n", "a"],
    ["x", "--mode", "z"],
    ["x", "--nope"],
    ["x", "--ratio"],
    ["--version"],
    ["-h"],
    ["x", "--co", "4"],
    ["x", "--ver"],
):
    try:
        print(build().parse_args(argv).count)
    except SystemExit as e:
        print("exit", e)
sys.stdout.flush()
print(build().format_usage())
print(build().format_help())
known, rest = build().parse_known_args(["x", "--other", "y"])
print(known.path, rest)
