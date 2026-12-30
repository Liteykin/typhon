"""What programs do with the result of a parser: change it, look into it and make one."""

import argparse
import json
import sys
from argparse import Namespace


def prepare(args: argparse.Namespace) -> argparse.Namespace:
    args.level = args.level or "info"
    args.count += 2
    args.extra = [1, 2]
    if args.name is None:
        args.name = "none"
    args.both = 3 if args.count > 2 else None
    return args


def run(args: argparse.Namespace) -> None:
    print(args.count + 1, args.name)
    print(vars(args))


p = argparse.ArgumentParser(prog="x")
p.add_argument("--level")
p.add_argument("--name")
p.add_argument("--count", type=int, default=0)
p.add_argument("--only-here", default="z")
args = prepare(p.parse_args(sys.argv[1:]))
print(args.level.upper() if args.level else "", args.count, args.extra, args.name, args.both)
print(args)
args.extra.append(3)
args.level = None
print(args.extra, args.level)

run(argparse.Namespace(count=len(sys.argv), name="x"))
run(Namespace(name="y", count=7))
print(Namespace(extra=[1], both=None), Namespace())
print(Namespace(extra=[1]) == Namespace(extra=[1]), Namespace(extra=[1]) == Namespace(extra=[2]))
try:
    print(Namespace().count)
except AttributeError as e:
    print(e)

d = vars(args)
print(d, d["count"], len(d), "count" in d, list(d), sorted(d))
print(dict(d) == {**vars(args)}, json.dumps(vars(args)))
args.count = 9
print(d["count"], vars(args).get("zz"), "zz" in vars(args), [k for k, v in args.__dict__.items() if v == 9])
print(vars(args).pop("count"), vars(args).pop("zz", None), vars(args).pop("name", "-"))
for name in ["count", "level", "only_here"][: len(sys.argv) + 2]:
    print(name, hasattr(args, name), getattr(args, name, "gone"))
    try:
        print(getattr(args, name), vars(args)[name])
    except AttributeError as e:
        print(e)
try:
    print(vars(args)["count"])
except KeyError as e:
    print("no", e)
setattr(args, "count", 5)
print(args, getattr(args, "count"), getattr(args, "only_here", None), getattr(args, "nowhere", 1))
