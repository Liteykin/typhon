"""What `platform` and `getpass` know about the computer and its user."""

import getpass
import os
import platform
import sys

uname = platform.uname()
print(uname, len(uname))
print(uname.system, uname.node, uname.release, uname.version, uname.machine)
print(uname[0] == uname.system, uname[-2] == uname.machine, list(uname)[:5] == [uname[n] for n in range(5)])
print(uname == platform.uname(), uname != platform.uname())
print(platform.system(), platform.node(), platform.release(), platform.version(), platform.machine())
print(platform.architecture(), platform.architecture(bits="x"), platform.architecture("", "x", "y"), platform.win32_ver())
print(platform.python_version(), platform.python_version_tuple(), platform.python_implementation())
# Only the build of a CPython has a text for these.
print(isinstance(platform.python_branch(), str), isinstance(platform.python_revision(), str))
print(platform.processor() == uname.processor == uname[5] == uname[-1])
if sys.platform == "darwin":
    print(platform.platform(), platform.platform(terse=True), platform.platform(aliased=True))
    print(platform.mac_ver(), platform.processor(), uname.processor, uname[5], platform.libc_ver())

for name in ("LOGNAME", "USER", "LNAME", "USERNAME"):
    os.environ.pop(name, None)
try:
    print(getpass.getuser() == getpass.getuser())
except OSError as error:
    print(error)
os.environ["USERNAME"] = "last"
print(getpass.getuser())
os.environ["LOGNAME"] = "first"
print(getpass.getuser())
try:
    raise getpass.GetPassWarning("shown")
except UserWarning as warning:
    print(type(warning).__name__, warning)
