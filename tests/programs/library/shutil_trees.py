# Only on Unix: Windows has no folders that nobody may open or change
"""Trees of folders that can only be removed in part, and what a program does about it."""

import os
import shutil
import tempfile
from collections.abc import Callable
from pathlib import Path


def show(error: BaseException) -> None:
    if isinstance(error, OSError):
        print(type(error).__name__, str(error).replace(folder, "..."), error.errno, error.strerror)


folder = tempfile.mkdtemp()


def noted(function: Callable[[str], object], path: str, error: BaseException) -> None:
    print("noted", function.__name__, path.replace(folder, "..."), end=" ")
    show(error)
    if function.__name__ == "unlink":
        os.chmod(os.path.dirname(path), 0o700)
        function(path)
    elif function.__name__ == "open":
        try:
            function(path)
        except TypeError as wrong:
            print(wrong)
        os.chmod(path, 0o700)


def tree(name: str) -> str:
    top = os.path.join(folder, name)
    os.makedirs(os.path.join(top, "locked"))
    os.makedirs(os.path.join(top, "closed"))
    for file in ("a", "locked/b", "closed/c"):
        with open(os.path.join(top, file), "w") as made:
            made.write("x")
    os.symlink("a", os.path.join(top, "link"))
    os.chmod(os.path.join(top, "locked"), 0o500)
    os.chmod(os.path.join(top, "closed"), 0)
    return top


def attempt(path: str) -> None:
    try:
        shutil.rmtree(path)
        print("gone", os.path.lexists(path))
    except OSError as error:
        show(error)


attempt("nothing")
attempt(os.path.join(folder, "nothing"))
try:
    shutil.rmtree(Path("nothing") / "here")
except OSError as error:
    show(error)
one = tree("one")
attempt(os.path.join(one, "closed"))
attempt(os.path.join(one, "locked"))
attempt(os.path.join(one, "a"))
attempt(os.path.join(one, "link"))
shutil.rmtree(one, ignore_errors=True)
print(sorted(os.listdir(one)))
shutil.rmtree(one, onexc=noted)
print(sorted(os.listdir(one)) if os.path.exists(one) else "gone")
os.chmod(os.path.join(one, "closed"), 0o700)
shutil.rmtree(Path(one))
print(os.path.exists(one))
shutil.rmtree("nothing", onexc=noted)
with open(os.path.join(folder, "file"), "w") as made:
    made.write("x")
shutil.rmtree(os.path.join(folder, "file"), onexc=noted)
shutil.rmtree(os.path.join(folder, "file"), True, onexc=noted)
os.symlink("nothing", os.path.join(folder, "dangling"))
attempt(os.path.join(folder, "dangling"))
os.symlink(folder, os.path.join(folder, "dir"))
attempt(os.path.join(folder, "dir"))
shutil.rmtree(folder)

place = tempfile.mkdtemp()
os.makedirs(place + "/a/b")
open(place + "/a/b/c", "w").close()
os.chmod(place + "/a/b", 0o500)


def stubborn(function: Callable[[str], object], path: str, error: BaseException) -> None:
    print(function.__name__, path.replace(place, "..."), str(error).replace(place, "..."))
    if function.__name__ == "unlink":
        function(path)


shutil.rmtree(place, onexc=stubborn)


def angry(function: Callable[[str], object], path: str, error: BaseException) -> None:
    print(function.__name__, path.replace(place, "..."), str(error).replace(place, "..."))
    raise error


try:
    shutil.rmtree(place, onexc=angry)
except OSError as error:
    print("raised", str(error).replace(place, "..."), error.errno, (error.filename or "").replace(place, "..."))
os.chmod(place + "/a/b", 0o700)
shutil.rmtree(place)
print(os.path.exists(place))
