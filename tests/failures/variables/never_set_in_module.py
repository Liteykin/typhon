"""A module variable whose `if` was never true."""

import sys

if len(sys.argv) > 9:
    last_word = 1
print("before")
print(last_word)
