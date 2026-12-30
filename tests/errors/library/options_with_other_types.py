"""What `argparse` finds has one type for each option."""

import argparse

parser = argparse.ArgumentParser()
parser.add_argument("--name")
parser.add_argument("--level", nargs="?", const=1, default="low")
parser.set_defaults(name=1, size=2)
found = parser.parse_args(["--name", "x"])
print(found.name, found.level, found.size)
print(found.missing)
