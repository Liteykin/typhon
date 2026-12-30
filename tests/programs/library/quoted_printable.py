"""Quoted-printable of random data, there and back, with every option."""
import binascii
import random

random.seed(5)
LETTERS = b"ab=.\t\r\n _=09AFaf\x00\xff~!"


def summary(data: bytes) -> str:
    return f"{len(data)} {binascii.crc32(data):08x}"


for size in (0, 1, 2, 3, 10, 74, 75, 76, 77, 78, 150, 155, 400, 3000):
    for source in (LETTERS, bytes(range(256)), b"abcdef gh", b" \t\n", b".\r\n"):
        data = bytes([source[random.randrange(len(source))] for _ in range(size)])
        for options in range(8):
            quoted = binascii.b2a_qp(data, bool(options & 1), bool(options & 2), bool(options & 4))
            back = binascii.a2b_qp(quoted, bool(options & 4))
            print(size, options, summary(quoted), summary(back))
        print(summary(binascii.a2b_qp(data)), summary(binascii.a2b_qp(data, header=True)))
