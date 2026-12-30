"""What only macOS has for files: flags, and modes and flags of links themselves."""

import os
import stat
import sys
import tempfile

if sys.platform == "darwin":
    with tempfile.TemporaryDirectory() as folder:
        file, link = folder + "/file", folder + "/link"
        with open(file, "w") as made:
            made.write("text")
        os.symlink("file", link)
        os.chflags(link, stat.UF_IMMUTABLE)
        try:
            open(file, "a")
        except PermissionError as error:
            print(error.strerror)
        os.chflags(file, 0)
        os.chflags(link, stat.UF_NODUMP, follow_symlinks=False)
        os.lchflags(link, stat.UF_IMMUTABLE)
        try:
            os.unlink(link)
        except PermissionError as error:
            print(error.strerror)
        os.lchflags(link, 0)
        os.lchmod(link, 0o600)
        print(stat.filemode(os.lstat(link).st_mode), stat.filemode(os.stat(link).st_mode & ~0o077))
        for run in (
            lambda: os.chflags("nothing", 0), lambda: os.lchflags("nothing", 0), lambda: os.lchmod("nothing", 0)
        ):
            try:
                run()
            except OSError as error:
                print(error)
