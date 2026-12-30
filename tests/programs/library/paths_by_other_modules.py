"""Functions for paths by the names of the modules that they come from."""

import genericpath
import os
import pathlib
import posixpath
import tempfile

print(posixpath.join("a", "b", "/c", "d"), posixpath.split("/a/b"), posixpath.sep, posixpath.normpath("a/../b//c"))
print(genericpath.exists("/"), genericpath.isdir("/"), genericpath.isfile("/nope"))
for names in ([], ["abc", "abd"], ["same", "same"], ["", "a"], ["/usr/lib", "/usr/local", "/usr/l"]):
    print(os.path.commonprefix(names), genericpath.commonprefix(names))
print(os.path.ismount("/"), os.path.ismount("/nope"), os.path.ismount("."), os.path.isjunction("/"), os.path.isdevdrive("/"))

os.environ["ONE"] = "1"
os.environ["TWO_X"] = "two"
for text in ["$ONE", "${ONE}x", "${ONE", "$", "$$ONE", "${TWO_X}/$TWO_X-$NO", "${NO}", "${}", "a$ b", "$ONEé", "$ONE${"]:
    print(repr(text), repr(os.path.expandvars(text)))


def touched() -> None:
    with tempfile.TemporaryDirectory() as top:
        path = pathlib.Path(top, "a")
        path.touch()
        path.touch()
        try:
            path.touch(exist_ok=False)
        except FileExistsError:
            print("there")
        try:
            pathlib.Path(top, "x/y").touch()
        except FileNotFoundError:
            print("no folder")
        print(path.exists())


touched()
