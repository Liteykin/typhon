"""A limit for calls that the program has already reached."""

import sys

print("before")
sys.setrecursionlimit(1)
print("after")
