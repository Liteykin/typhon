"""An action for an option that `argparse` doesn't have."""

import argparse

parser = argparse.ArgumentParser()
parser.add_argument("--version", action="version", version="1")
parser.add_argument("--more", action="helpful")
print(parser.parse_args([]).more)
