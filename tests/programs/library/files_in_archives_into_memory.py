"""Files inside of tar archives, read part by part or into memory which is there already."""
import io
import tarfile
file = io.BytesIO()
with tarfile.open(fileobj=file, mode="w") as archive:
    info = tarfile.TarInfo("a")
    data = b"first line\nsecond line\n" * 9000
    info.size = len(data)
    archive.addfile(info, io.BytesIO(data))
file.seek(0)
with tarfile.open(fileobj=file) as archive:
    entry = archive.extractfile("a")
    assert entry is not None
    print(entry.peek(3)[:9], entry.tell(), entry.read1(5), entry.read1(0), entry.tell())
    some = bytearray(8)
    print(entry.readinto(some), some, entry.readinto1(some), some, entry.tell())
    print(entry.readinto(memoryview(some)[2:4]), some, entry.readinto1(memoryview(some)[7:]), some)
    large = bytearray(300000)
    count = entry.readinto(large)
    print(count, large[count - 5:count], entry.peek(), entry.read1(), entry.readinto(large))
    print(entry.seek(-4, 2), entry.read1(), entry.readable(), entry.writable(), entry.name, entry.mode)
    entry.close()
    for number in range(5):
        try:
            if number == 0:
                entry.peek()
            elif number == 1:
                entry.read1()
            elif number == 2:
                entry.readinto(some)
            elif number == 3:
                entry.readinto1(some)
            else:
                entry.read()
        except ValueError as error:
            print(number, error)
