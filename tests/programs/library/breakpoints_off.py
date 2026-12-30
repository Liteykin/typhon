"""`breakpoint` does nothing if the environment says so."""

import os

os.environ["PYTHONBREAKPOINT"] = "0"
breakpoint()
print("on")
