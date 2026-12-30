"""`argparse` with groups, options that exclude each other, and defaults in the help."""

import argparse

p = argparse.ArgumentParser(prog="g", formatter_class=argparse.ArgumentDefaultsHelpFormatter)
g = p.add_argument_group("network", "about the network")
g.add_argument("--host", default="localhost", help="the host")
g.add_argument("--port", type=int, default=80, help="the port")
m = p.add_mutually_exclusive_group()
m.add_argument("--json", action="store_true", help="as json")
m.add_argument("--csv", action="store_true", help="as csv")
p.add_argument("--size", nargs=2, type=int, metavar=("W", "H"), help="the size")
p.add_argument("--level", type=int, choices=range(1, 4), default=2, help="a level")
p.add_argument("--opt", nargs="?", const="yes", default="no", help="maybe")
p.add_argument("--flag", action=argparse.BooleanOptionalAction, default=True, help="on or off")
args = p.parse_args(["--port", "8080", "--json", "--size", "3", "4", "--opt", "--no-flag"])
print(args.host, args.port, args.json, args.csv, args.size, args.level, args.opt, args.flag)
print("port" in args)
p.print_help()
try:
    p.parse_args(["--json", "--csv"])
except SystemExit as e:
    print(e.code)
p.set_defaults(host="h")
print(p.parse_args([]).host)
