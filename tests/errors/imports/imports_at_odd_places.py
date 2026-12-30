"""Imports that can't be followed."""

import typing
from _typeshed import StrPath
from collections import missing
from curses import window

import prelude

if typing.TYPE_CHECKING:
    from collections.abc import Sequence
else:
    Sequence = list


class A:
    import math


lazy import json
lazy from math import missing2
