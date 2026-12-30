"""Random archives in the format of tar, whole and broken."""

import io
import random
import sys
import tarfile
from tarfile import TarInfo

random.seed(int(sys.argv[1]))
NAMES = ["a", "b.txt", "dir", "dir/x", "ä" * 3, "../up", "x" * 101, "p/" * 70 + "q", "/abs", "é" * 60, "end/"]
PLAIN = [name for name in NAMES if name.isascii()]
KINDS = [b"0", b"0", b"0", b"5", b"2", b"1", b"6", b"3", b"7", b"\0"]


def made(is_ascii: bool) -> bytes:
    out = io.BytesIO()
    headers = random.choice([None, None, {"comment": "all", "uname": "other"}])
    with tarfile.open(fileobj=out, mode="w", format=random.randrange(3), pax_headers=headers) as tar:
        for name in random.sample(PLAIN if is_ascii else NAMES, random.randrange(5)):
            info = TarInfo(name)
            info.type = random.choice(KINDS)
            info.mode = random.choice([0o644, 0o7777, 0])
            info.mtime = random.choice([0, 5, 1.5, 2**33, 2.5e9, 10**9])
            info.uid, info.gid = random.choice([0, 501, 2**21]), random.choice([0, 20, 2**21 - 1])
            info.uname, info.gname = random.choice(["", "me", "u" if is_ascii else "ü", "u" * 33]), random.choice(["", "us"])
            info.linkname = random.choice(["", "a", "b.txt", "../x", "l" * 101]) if info.type in b"12" else ""
            info.pax_headers = random.choice([{}, {}, {"x": "e" if is_ascii else "é"}, {"mtime": "7.25"}, {"size": "3"}, {"uid": "x"}])
            data = bytes(random.choices(b"abc\0z" if is_ascii else b"abc\0\xff", k=random.choice([0, 3, 512, 700])))
            info.size = len(data) if info.isreg() else 0
            try:
                tar.addfile(info, io.BytesIO(data))
            except ValueError as error:
                print(error)
    return out.getvalue().rstrip(b"\0").ljust(random.choice([0, 1024, 5120]), b"\0")


def broken(data: bytes) -> bytes:
    changed = bytearray(data)
    for _ in range(random.randrange(3)):
        if not changed:
            break
        at = random.randrange(len(changed))
        if changed[at] < 128 or at % 512 not in range(329):
            # Only numbers can start with other bytes, as names have to stay texts.
            is_number = at % 512 in (100, 108, 116, 124, 136)
            changed[at] = random.choice([0, 48, 49, 57, 32, random.randrange(256 if is_number else 128)])
        block = at // 512 * 512
        if random.random() < 0.8 and len(changed) >= block + 512:
            # Let the checksum be right in spite of that.
            total = sum(changed[block:block + 148]) + 256 + sum(changed[block + 156:block + 512])
            changed[block + 148:block + 156] = f"{total:06o}\0 ".encode()
    if random.random() < 0.1:
        del changed[random.randrange(len(changed) + 1):]
    return bytes(changed)


for _ in range(300):
    can_break = random.random() < 0.8
    whole = made(can_break)
    print(len(whole))
    for _ in range(6):
        data = broken(whole) if can_break else whole
        mode = random.choice(["r", "r:", "r|"])
        try:
            with tarfile.open(fileobj=io.BytesIO(data), mode=mode, ignore_zeros=random.random() < 0.1) as tar:
                for info in tar:
                    print(ascii(info.name), info.type, info.mode, info.uid, info.gid, info.size, info.mtime, end=" ")
                    print(ascii(info.linkname), ascii(info.uname), ascii(info.gname), info.offset, info.offset_data)
                    print(ascii(info.pax_headers), info.devmajor, info.devminor, info.chksum)
                    try:
                        found = tarfile.data_filter(info, "/nofolder")
                        print(ascii(found.name), ascii(found.linkname))
                    except tarfile.FilterError as error:
                        print(type(error).__name__, ascii(str(error)))
                    if info.isreg() and info.size < 100000:
                        file = tar.extractfile(info)
                        if file is not None:
                            print(file.read()[:20])
        except (tarfile.TarError, OSError, KeyError, ValueError, OverflowError) as error:
            print(type(error).__name__, ascii(str(error)))
