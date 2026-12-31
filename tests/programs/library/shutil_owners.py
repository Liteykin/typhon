# Only on Unix: Windows has no such owners
"""What `shutil` does with the owners of files and with the numbers of a disk."""

import os
import shutil
import tarfile
import tempfile

folder = tempfile.mkdtemp()
os.mkdir(os.path.join(folder, "deep"))
path = os.path.join(folder, "deep", "a.txt")
open(path, "w").close()
made = shutil.make_archive(os.path.join(folder, "part"), "tar", folder, "deep", owner="root", group="daemon")
with tarfile.open(made) as archive:
    for entry in sorted(archive.getmembers(), key=lambda entry: entry.name):
        print(entry.name, entry.uid, entry.gid, entry.uname, entry.gname)

for what in range(3):
    try:
        if what == 0:
            shutil.chown(path)
        elif what == 1:
            shutil.chown(path, "nobody-like-that")
        else:
            shutil.chown(path, group="nobody-like-that")
    except (ValueError, LookupError) as error:
        print(what, type(error).__name__, error)
shutil.chown(path, os.getuid(), os.getgid())
shutil.chown(path, group=os.getgid(), follow_symlinks=False)
print(os.stat(path).st_uid == os.getuid())

disk, system = shutil.disk_usage(folder), os.statvfs(folder)
print(disk.total == system.f_blocks * system.f_frsize)
shutil.rmtree(folder)
