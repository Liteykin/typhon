"""A file that is imported raises the limit for calls, and has a function that sets another one."""

import sys

from deeper import put

print(sys.getrecursionlimit())
for limit in [3000, 4000]:
    put(limit)
print(sys.getrecursionlimit())
