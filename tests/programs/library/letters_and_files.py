"""`base64` between files, the alphabets of `binascii`, and long data."""

import base64
import binascii
import io
import warnings
import zlib

for alphabet in (
    binascii.BASE64_ALPHABET, binascii.URLSAFE_BASE64_ALPHABET, binascii.CRYPT_ALPHABET, binascii.UU_ALPHABET,
    binascii.BINHEX_ALPHABET,
):  # fmt: skip
    text = binascii.b2a_base64(bytes(range(256)), alphabet=alphabet, padded=False, newline=False)
    try:
        print(text, binascii.a2b_base64(text, alphabet=alphabet, padded=False) == bytes(range(256)))
    except binascii.Error as error:
        # One of them has a `=`, which can't be read again.
        print(text, error)
print(binascii.BASE32_ALPHABET, binascii.BASE32HEX_ALPHABET)
print(binascii.BASE85_ALPHABET, binascii.Z85_ALPHABET, binascii.ASCII85_ALPHABET)

data = bytes([number * number % 251 for number in range(5000)])
source, target, back = io.BytesIO(data), io.BytesIO(), io.BytesIO()
base64.encode(source, target)
target.seek(0)
base64.decode(target, back)
print(target.getvalue()[:100], len(target.getvalue()), back.getvalue() == data)
print(target.getvalue() == base64.encodebytes(data), base64.decodebytes(target.getvalue()) == data)

for size in (0, 1, 2, 3, 4, 5, 127, 128, 129, 255, 256, 300, 5000):
    part = data[:size]
    print(size, zlib.crc32(part), zlib.adler32(part), binascii.crc_hqx(part, 7), zlib.crc32(part, 99))
    assert base64.b64decode(base64.b64encode(part)) == part
    assert base64.b32decode(base64.b32encode(part)) == part
    assert base64.b85decode(base64.b85encode(part)) == part
    assert base64.z85decode(base64.z85encode(part)) == part
    assert base64.a85decode(base64.a85encode(part, wrapcol=70)) == part
    assert base64.b16decode(base64.b16encode(part)) == part
    assert binascii.unhexlify(part.hex(":"), ignorechars=b":") == part
print(zlib.adler32(b"\xff" * 20000), zlib.adler32(bytearray(b"\xff" * 5537), 0xFFF0FFF0))
print(binascii.crc32(bytearray(b"abc")), binascii.crc32(memoryview(data)[1:200]), binascii.crc_hqx(bytearray(b"a"), -1))

with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    print(base64.urlsafe_b64decode("ab+/-_"), base64.b64decode("ab+/-_AA", "-_"), base64.b64decode("ab+-", b"-_", True))
for warning in caught:
    print(warning.category.__name__, warning.message)

for number in range(8):
    try:
        match number:
            case 0:
                binascii.b2a_base64(b"", alphabet=b"abc")
            case 1:
                binascii.a2b_base32(b"", alphabet=b"abc")
            case 2:
                binascii.b2a_base85(b"", wrapcol=-1)
            case 3:
                base64.b64encode(b"", b"+")
            case 4:
                base64.b64decode("ä")
            case 5:
                base64.b16encode(b"", wrapcol=-1)
            case 6:
                binascii.unhexlify("abc")
            case _:
                base64.b32decode("0E1=====", map01="LL")
    except ValueError as error:
        print(type(error).__name__, error)
print(base64.b32decode("M01FE===", map01="L"), base64.b32decode(b"m01fe===", True, b"I"),
      issubclass(binascii.Error, ValueError))

# Long data is read in larger steps, and anything can be in the middle of one.
for place in range(4000, 4070, 3):
    for wrong in (b"\n", b"=", b"!"):
        for number, text in enumerate([base64.b64encode(data), base64.b32encode(data), base64.b85encode(data),
                                       base64.b16encode(data)]):
            text = text[:place] + wrong + text[place + place % 2 :]
            try:
                match number:
                    case 0:
                        found = binascii.a2b_base64(text, ignorechars=b"\n") if place % 5 else base64.b64decode(text)
                    case 1:
                        found = base64.b32decode(text, ignorechars=b"\n=")
                    case 2:
                        found = base64.b85decode(text, ignorechars=b"\n")
                    case _:
                        found = base64.b16decode(text, ignorechars=b"\n=")
                print(place, wrong, number, len(found), zlib.crc32(found))
            except ValueError as error:
                print(place, wrong, number, error)
taken = bytearray(b"0123456789" * 100)
print(len(taken.take_bytes()), taken, taken.take_bytes())
taken.extend(b"abc")
print(taken.take_bytes(), taken)
