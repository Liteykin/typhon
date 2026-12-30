"""`argparse` with commands that set the function to call."""

import argparse


def positive(text: str) -> int:
    n = int(text)
    if n <= 0:
        raise argparse.ArgumentTypeError(f"{text} is not positive")
    return n


def cmd_run(args: argparse.Namespace) -> None:
    print("run", args.n)


def cmd_stop(args: argparse.Namespace) -> None:
    print("stop", args.force)


p = argparse.ArgumentParser(
    prog="svc", formatter_class=argparse.RawDescriptionHelpFormatter, description="Line one\n  line two"
)
sub = p.add_subparsers()
r = sub.add_parser("run")
r.add_argument("-n", type=positive, default=1)
r.set_defaults(func=cmd_run)
s = sub.add_parser("stop")
s.add_argument("--force", action="store_true")
s.set_defaults(func=cmd_stop)
for argv in (["run", "-n", "4"], ["stop", "--force"], ["run"]):
    args = p.parse_args(argv)
    args.func(args)
try:
    p.parse_args(["run", "-n", "-4"])
except SystemExit as e:
    print(e.code)
p.print_help()
