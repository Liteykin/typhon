"""`base64` for random bytes and for damaged texts, with every alphabet."""

import base64
import binascii
import random

random.seed(5)
D = base64.b64decode
letters = "ABab01+/"


def tried(text: str) -> None:
    for strict in (False, True):
        try:
            print(text, strict, D(text, validate=strict))
        except binascii.Error as e:
            print(text, strict, type(e), e)
    try:
        print(base64.b64decode(text, padded=False))
    except ValueError as e:
        print(e)
    try:
        print(base64.b32decode(text.replace("=", "========"[: random.randrange(9)]), True))
    except binascii.Error as e:
        print(e)


for size in range(0, 9):
    for _ in range(40 * size + 1):
        text = "".join([random.choice(letters) for _ in range(size)])
        for _ in range(random.randrange(4)):
            place = random.randrange(size + 1)
            text = text[:place] + random.choice("===!\n") + text[place:]
        tried(text)
        for end in range(1, 5):
            if random.random() < 0.3:
                tried(text + "=" * end)
for size in list(range(40)) + [57, 58, 200]:
    data = bytes([random.randrange(256) for _ in range(size)])
    for encode in (base64.b64encode, base64.standard_b64encode, base64.b32encode, base64.b16encode,
                   base64.encodebytes, binascii.hexlify):
        print(encode(data))
    print(base64.urlsafe_b64encode(data), base64.urlsafe_b64decode(base64.urlsafe_b64encode(data)) == data)
    print(base64.b64encode(data, b".:"), base64.b64decode(base64.b64encode(data, b".:"), b".:") == data)
    print(
        binascii.crc32(data),
        binascii.crc32(data, 77),
        binascii.b2a_base64(data),
        binascii.b2a_base64(data, newline=False),
    )
    print(base64.b64encode(data, padded=False), base64.decodebytes(base64.encodebytes(data)) == data)
    print(base64.b32decode(base64.b32encode(data)) == data, base64.b16decode(base64.b16encode(data)) == data)
for text in ("616", "zz", "ab", "AB", "é"):
    try:
        print(base64.b16decode(text), binascii.unhexlify(text))
    except ValueError as e:
        print(type(e).__name__, e)
print(base64.b64encode("hällo".encode()).decode(), base64.b32decode("M1======", map01="L"))
