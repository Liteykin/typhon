"""The library ends in the middle if it needs a module that the program has a file for."""

import genericpath
import os.path

print(genericpath.NAME, os.path.exists("a"))
