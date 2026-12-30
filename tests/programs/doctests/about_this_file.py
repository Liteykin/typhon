"""What this file is for.

    Usage: x
      more
    end   
"""
import os


def folder() -> str:
    return os.path.dirname(__file__)


print(repr(__doc__), os.path.basename(__file__), __file__ == os.path.join(folder(), "about_this_file.py"))
print(__name__, os.path.basename(folder()))
