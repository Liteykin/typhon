"""`argparse` where the names of the arguments aren't written out."""

import argparse

name = "-c"
parser = argparse.ArgumentParser()
parser.add_argument("-b", dest="b" + "c", type=int, default=1)
parser.add_argument(name, type=int)
parser.add_argument("-e", dest=name)
print(parser.parse_args([]))
