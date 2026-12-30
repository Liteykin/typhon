# macOS: SF_SUPPORTED SF_SYNTHETIC
# What the numbers in `st_mode` and `st_flags` mean.
import sys

ST_MODE = 0
ST_INO = 1
ST_DEV = 2
ST_NLINK = 3
ST_UID = 4
ST_GID = 5
ST_SIZE = 6
ST_ATIME = 7
ST_MTIME = 8
ST_CTIME = 9

S_IFDIR = 0o040000
S_IFCHR = 0o020000
S_IFBLK = 0o060000
S_IFREG = 0o100000
S_IFIFO = 0o010000
S_IFLNK = 0o120000
S_IFSOCK = 0o140000
S_IFDOOR = 0
S_IFPORT = 0
S_IFWHT = 0o160000 if sys.platform == "darwin" else 0

S_ISUID = 0o4000
S_ISGID = 0o2000
S_ENFMT = 0o2000
S_ISVTX = 0o1000
S_IREAD = 0o0400
S_IWRITE = 0o0200
S_IEXEC = 0o0100
S_IRWXU = 0o0700
S_IRUSR = 0o0400
S_IWUSR = 0o0200
S_IXUSR = 0o0100
S_IRWXG = 0o0070
S_IRGRP = 0o0040
S_IWGRP = 0o0020
S_IXGRP = 0o0010
S_IRWXO = 0o0007
S_IROTH = 0o0004
S_IWOTH = 0o0002
S_IXOTH = 0o0001

UF_SETTABLE = 0x0000FFFF
UF_NODUMP = 0x00000001
UF_IMMUTABLE = 0x00000002
UF_APPEND = 0x00000004
UF_OPAQUE = 0x00000008
UF_NOUNLINK = 0x00000010
UF_COMPRESSED = 0x00000020
UF_TRACKED = 0x00000040
UF_DATAVAULT = 0x00000080
UF_HIDDEN = 0x00008000
SF_SETTABLE = 0x3FFF0000 if sys.platform == "darwin" else 0xFFFF0000
SF_ARCHIVED = 0x00010000
SF_IMMUTABLE = 0x00020000
SF_APPEND = 0x00040000
SF_RESTRICTED = 0x00080000
SF_NOUNLINK = 0x00100000
SF_SNAPSHOT = 0x00200000
SF_FIRMLINK = 0x00800000
SF_DATALESS = 0x40000000
SF_SUPPORTED = 0x009F0000
SF_SYNTHETIC = 0xC0000000

FILE_ATTRIBUTE_READONLY = 1
FILE_ATTRIBUTE_HIDDEN = 2
FILE_ATTRIBUTE_SYSTEM = 4
FILE_ATTRIBUTE_DIRECTORY = 16
FILE_ATTRIBUTE_ARCHIVE = 32
FILE_ATTRIBUTE_DEVICE = 64
FILE_ATTRIBUTE_NORMAL = 128
FILE_ATTRIBUTE_TEMPORARY = 256
FILE_ATTRIBUTE_SPARSE_FILE = 512
FILE_ATTRIBUTE_REPARSE_POINT = 1024
FILE_ATTRIBUTE_COMPRESSED = 2048
FILE_ATTRIBUTE_OFFLINE = 4096
FILE_ATTRIBUTE_NOT_CONTENT_INDEXED = 8192
FILE_ATTRIBUTE_ENCRYPTED = 16384
FILE_ATTRIBUTE_INTEGRITY_STREAM = 32768
FILE_ATTRIBUTE_VIRTUAL = 65536
FILE_ATTRIBUTE_NO_SCRUB_DATA = 131072

def S_IMODE(mode: int, /) -> int:
    return mode & 0o7777

def S_IFMT(mode: int, /) -> int:
    return mode & 0o170000

def S_ISDIR(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFDIR

def S_ISCHR(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFCHR

def S_ISBLK(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFBLK

def S_ISREG(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFREG

def S_ISFIFO(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFIFO

def S_ISLNK(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFLNK

def S_ISSOCK(mode: int, /) -> bool:
    return mode & 0o170000 == S_IFSOCK

def S_ISDOOR(mode: int, /) -> bool:
    return False

def S_ISPORT(mode: int, /) -> bool:
    return False

def S_ISWHT(mode: int, /) -> bool:
    return S_IFWHT != 0 and mode & 0o170000 == S_IFWHT

def filemode(mode: int, /) -> str:
    kinds = {S_IFDIR: "d", S_IFCHR: "c", S_IFBLK: "b", S_IFREG: "-", S_IFIFO: "p", S_IFLNK: "l", S_IFSOCK: "s"}
    kind = "w" if S_ISWHT(mode) else kinds.get(mode & 0o170000, "?")
    letters = ["-rwx"[place % 3 + 1] if mode >> 8 - place & 1 else "-" for place in range(9)]
    for bit, place, letter in ((S_ISUID, 2, "s"), (S_ISGID, 5, "s"), (S_ISVTX, 8, "t")):
        if mode & bit:
            letters[place] = letter if letters[place] == "x" else letter.upper()
    return kind + "".join(letters)

STATX_ATTR_COMPRESSED = 4
STATX_ATTR_IMMUTABLE = 16
STATX_ATTR_APPEND = 32
STATX_ATTR_NODUMP = 64
STATX_ATTR_ENCRYPTED = 2048
STATX_ATTR_AUTOMOUNT = 4096
STATX_ATTR_MOUNT_ROOT = 8192
STATX_ATTR_VERITY = 1048576
STATX_ATTR_DAX = 2097152
STATX_ATTR_WRITE_ATOMIC = 4194304
