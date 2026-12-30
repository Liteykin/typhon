"""Quoted-printable, uuencoded and checked bytes."""

import binascii
import random
import sys

random.seed(int(sys.argv[1]))
LETTERS = [b" ", b"\t", b"\n", b"\r\n", b"\r", b"=", b"_", b".", b"a", b"Z", b"4", b"F", b"\0", b"\x80", b"~", b"=41", b"=\n", b"=\r\n"]


def some(size: int) -> bytes:
    return b"".join([random.choice(LETTERS) for _ in range(size)])


for _ in range(2000):
    data = some(random.randrange(random.choice([4, 12, 200])))
    print(binascii.b2a_qp(data))
    print(binascii.b2a_qp(data, quotetabs=True), binascii.b2a_qp(data, istext=False), binascii.b2a_qp(data, header=True))
    print(binascii.a2b_qp(data), binascii.a2b_qp(data, header=True), binascii.crc_hqx(data, random.randrange(1 << 16)))
    line = binascii.b2a_uu(data[:45], backtick=random.random() < 0.5)
    print(line, binascii.a2b_uu(line))
    broken = bytes([random.choice(b"!\"#$%&") if random.random() < 0.9 else random.randrange(256)]) + data[:9]
    try:
        print(binascii.a2b_uu(broken))
    except binascii.Error as error:
        print(broken, error)
