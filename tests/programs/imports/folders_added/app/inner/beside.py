"""Beside the program, and it adds a folder of its own."""

import os
import sys

sys.path.append(os.path.join(os.path.dirname(__file__), "..", "..", "last"))
from final import FINAL
from final import WHERE as LAST

NAME = f"beside, {FINAL}"
WHERE = __file__
