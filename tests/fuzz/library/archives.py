"""Random archives, whole and broken."""

import io
import random
import sys
from zipfile import BadZipFile, ZipFile, ZipInfo

random.seed(int(sys.argv[1]))
NAMES = ["a", "b.txt", "dir/", "dir/x", "ä", "../up", "x" * 40, "a\\b"]


def made() -> bytes:
    out = io.BytesIO()
    out.write(random.choice([b"", b"", b"in front"]))
    with ZipFile(out, "w") as archive:
        for name in random.sample(NAMES, random.randrange(4)):
            info = ZipInfo(name, (random.randrange(1980, 2108), random.randrange(1, 13), 5, 6, 7, random.randrange(60)))
            info.compress_type = random.choice([0, 8, 8, 12])
            info.comment = random.choice([b"", b"", b"about"])
            info.extra = random.choice([b"", b"", b"\x01\x99\x01\0a", b"\x75\x70\x06\0\x01abcde", b"abc"])
            info.external_attr = random.choice([0, 0o644 << 16, 0o40755 << 16 | 16])
            data = bytes(random.choices(b"abc\0\xff", k=random.choice([0, 3, 50, 9000])))
            if random.random() < 0.3:
                with archive.open(info, "w", force_zip64=random.random() < 0.5) as file:
                    for at in range(0, len(data), 1000):
                        file.write(data[at:at + 1000])
            else:
                archive.writestr(info, data)
        archive.comment = random.choice([b"", b"", b"note", b"PK\5\6"])
    return out.getvalue()


def broken(data: bytes) -> bytes:
    changed = bytearray(data)
    for _ in range(random.randrange(3)):
        at = random.randrange(len(changed))
        if random.random() < 0.6:
            marks = [i for i in range(len(changed) - 1) if changed[i] == 80 and changed[i + 1] == 75]
            at = min(random.choice(marks or [0]) + random.randrange(46), len(changed) - 1)
        changed[at] = random.choice([0, 1, 2, 8, 255, random.randrange(256)])
    if random.random() < 0.1:
        del changed[random.randrange(len(changed)):]
    return bytes(changed)


for _ in range(400):
    whole = made()
    print(len(whole), whole[-60:])
    for _ in range(6):
        try:
            archive = ZipFile(io.BytesIO(broken(whole)))
        except (BadZipFile, NotImplementedError, UnicodeDecodeError) as error:
            print(type(error).__name__, error)
            continue
        print(archive.comment, archive.start_dir)
        for info in archive.infolist():
            print(ascii(info.filename), info, info.CRC, info.date_time, info.extra, info.comment, info.header_offset)
            print(info.flag_bits, info.create_system, info.create_version, info.extract_version, info.internal_attr)
            try:
                print(archive.read(info)[:30])
            except (BadZipFile, NotImplementedError, RuntimeError, UnicodeDecodeError, OSError, EOFError) as error:
                print(type(error).__name__, error)
            except Exception as error:
                print(type(error).__name__, error)
