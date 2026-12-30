"""Bits that are only a member together with others can't be left over."""

import sys
from enum import Flag


class Perm(Flag):
    R = 1
    BOTH = 6


both = Perm(7)
print(both, both & Perm.BOTH)
print(both & Perm(2 * len(sys.argv)))
print((Perm.R | Perm(2 * len(sys.argv))).name)
