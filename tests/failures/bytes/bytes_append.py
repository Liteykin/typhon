"""`append` of a number that is too large for a byte."""

import sys

sizes = [299 + len(sys.argv)]
grown = bytearray(b"x")
grown.append(sizes[0])
