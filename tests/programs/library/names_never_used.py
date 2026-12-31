# Only on Unix: there is no `webbrowser` on Windows yet.
"""Functions that are only imported. What they need must not get into the way of the program."""

import subprocess
from fileinput import input
from subprocess import CalledProcessError, check_call, check_output, run
from webbrowser import open

print("nothing is opened or read")
print(subprocess.PIPE)
