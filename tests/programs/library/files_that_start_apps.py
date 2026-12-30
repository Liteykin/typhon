# Only on Windows: only there, the store starts its apps with files like these.
"""Files that nothing can open, but that are there."""

import os
import shutil
import subprocess
import tempfile
from collections.abc import Callable
from pathlib import Path

folder = os.path.realpath(tempfile.mkdtemp())
name = os.path.join(folder, "app.exe")
tool = Path(__file__).parents[2] / "support" / "alias.py"
subprocess.run([os.environ.get("TYPHON_PYTHON", "python3"), str(tool), name], check=True)


def attempt(what: str, act: Callable[[], object]) -> None:
    try:
        print(what, str(act()).replace(folder, "FOLDER"))
    except (OSError, ValueError) as problem:
        print(what, type(problem).__name__, str(problem).replace("\\\\", "\\").replace(folder, "FOLDER"))


attempt("stat", lambda: (os.stat(name).st_mode, os.stat(name).st_size, os.lstat(name).st_mode, os.lstat(name).st_size))
attempt("exists", lambda: (os.path.exists(name), os.path.lexists(name), os.access(name, os.F_OK)))
attempt("is", lambda: (os.path.isfile(name), os.path.isdir(name), os.path.islink(name), Path(name).is_file()))
attempt("whole path", lambda: os.path.realpath(name))
attempt("same", lambda: os.path.samefile(name, os.path.join(folder, ".", "APP.EXE")))
attempt("which", lambda: shutil.which("app", path=folder))
attempt("read", lambda: open(name).read())
attempt("link", lambda: os.readlink(name))
with os.scandir(folder) as entries:
    for entry in entries:
        print(entry.name, entry.is_file(), entry.is_dir(), entry.is_symlink(), entry.stat().st_mode)
attempt("copy", lambda: shutil.copyfile(name, name + ".copy"))
attempt("remove", lambda: os.remove(name))
print(os.listdir(folder))
shutil.rmtree(folder)

# Some file systems of Windows have numbers with more than 64 bits.
here = os.stat(__file__)
print(here.st_dev, here.st_ino, here.st_nlink, os.lstat(__file__).st_ino == here.st_ino)
