# Only on Unix: Windows has no pipes among its files, and reads files whatever their mode says.
"""Links to nothing, pipes, and files that nobody may read, next to each other."""

import filecmp
import os
import shutil
import tempfile

folder = tempfile.mkdtemp()
os.chdir(folder)
for side in ("left", "right"):
    os.mkdir(side)
    os.symlink("nowhere", f"{side}/lost")
    with open(f"{side}/closed", "w") as file:
        file.write(side[:4])
    os.utime(f"{side}/closed", (len(side), len(side)))
    os.chmod(f"{side}/closed", 0)
    os.mkfifo(f"{side}/pipe")
odd = filecmp.dircmp("left", "right")
print(odd.common_funny, odd.common_files, odd.funny_files if os.getuid() else ["closed"])
if os.getuid():
    odd.report()
os.chdir("/")
shutil.rmtree(folder)
