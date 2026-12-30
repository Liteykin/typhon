import os
import stat
import sys

names = [stat.S_IFDIR, stat.S_IFCHR, stat.S_IFBLK, stat.S_IFREG, stat.S_IFIFO, stat.S_IFLNK, stat.S_IFSOCK, 0]
for kind in names:
    for mode in (0o755, 0o644, 0o4755, 0o4644, 0o2711, 0o2700, 0o1777, 0o1776, 0o7000, 0):
        whole = kind | mode
        print(stat.filemode(whole), oct(stat.S_IMODE(whole)), oct(stat.S_IFMT(whole)))
    print(stat.S_ISDIR(kind), stat.S_ISCHR(kind), stat.S_ISBLK(kind), stat.S_ISREG(kind), stat.S_ISFIFO(kind))
    print(stat.S_ISLNK(kind), stat.S_ISSOCK(kind), stat.S_ISDOOR(kind), stat.S_ISPORT(kind), stat.S_ISWHT(kind))

mode = os.stat(sys.argv[0]).st_mode
print(stat.S_ISREG(mode), stat.filemode(os.stat(".").st_mode)[0], bool(mode & stat.S_IRUSR))
print(stat.ST_SIZE, stat.S_IRWXU, stat.S_IXOTH, stat.UF_HIDDEN, stat.SF_SETTABLE, stat.FILE_ATTRIBUTE_VIRTUAL)
