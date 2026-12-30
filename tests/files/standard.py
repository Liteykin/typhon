"""The program's input, arguments and exit code."""

import sys
from typing import TextIO

out: TextIO = sys.stderr if len(sys.argv) > 99 else sys.stdout
print("chosen", file=out)
print(sys.argv[2:], sys.maxsize, sys.byteorder, sys.platform)
for line in sys.stdin:
    line = line.rstrip()
    if line == "stop":
        break
    print("got", line)
print(repr(sys.stdin.readline()))
print(repr(input()))
print(repr(input("prompt> ")))
rest = sys.stdin.read()
print(repr(rest))
try:
    input()
except EOFError as e:
    print("EOF", e)
sys.exit(len(rest))
