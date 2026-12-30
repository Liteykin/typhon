import gzip
import sys
import zlib
from io import BytesIO
from random import Random

numbers = Random(int(sys.argv[1]))

for _ in range(60):
    parts = [numbers.randbytes(numbers.randrange(1, 9)) for _ in range(numbers.randrange(1, 20))]
    data = b"\n".join([numbers.choice(parts) for _ in range(numbers.choice((1, 10, 1000, 10000)))])
    packed = gzip.compress(data, numbers.randrange(1, 10), mtime=numbers.randrange(2**32))
    packed += gzip.compress(data[:50]) * numbers.randrange(2) + bytes(numbers.randrange(3))
    print(len(packed), zlib.crc32(packed))
    for is_whole in (True, False):
        try:
            with gzip.GzipFile(fileobj=BytesIO(packed)) as file:
                for _ in range(20 if is_whole else 0):
                    size = numbers.choice((-1, 0, 1, 10, 500, 20000))
                    kind = numbers.randrange(5)
                    if kind == 0:
                        print(zlib.crc32(file.read(size)), end=" ")
                    elif kind == 1:
                        print(file.readline(size)[:20], end=" ")
                    elif kind == 2:
                        print(file.seek(numbers.randrange(len(data) + 10)), end=" ")
                    elif kind == 3:
                        print(file.seek(numbers.randrange(-9, 99), 1), end=" ")
                print(file.tell(), zlib.crc32(file.read()))
        except (EOFError, gzip.BadGzipFile, zlib.error) as error:
            print(type(error).__name__)
        broken = bytearray(packed)
        broken[numbers.randrange(len(broken))] ^= 1 << numbers.randrange(8)
        packed = bytes(broken[: numbers.randrange(len(broken) + 1)]) if numbers.random() < 0.5 else bytes(broken)
