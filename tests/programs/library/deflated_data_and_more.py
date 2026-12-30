"""What `zlib` objects do after the end of their data, and with data that is damaged anywhere."""

import base64
import zlib
from collections.abc import Callable


def attempt(act: Callable[[], object]) -> None:
    try:
        print(act())
    except zlib.error as error:
        print("error", error)
    except ValueError as error:
        print("ValueError", error)


whole = zlib.compress(b"abc")
reader = zlib.decompressobj()
print(reader.decompress(whole), reader.eof, reader.unused_data)
print(reader.decompress(b"x"), reader.unused_data, reader.decompress(b"y", 1), reader.unused_data)
twin = reader.copy()
print(twin.eof, twin.unused_data, twin.decompress(b"z"), twin.unused_data, reader.unused_data)
print(reader.flush(), reader.flush(), reader.eof)
attempt(lambda: reader.decompress(b"more"))
attempt(lambda: reader.decompress(b""))
attempt(lambda: reader.copy())
print(reader.unused_data)

reader = zlib.decompressobj()
print(reader.decompress(whole, 1), reader.eof, len(reader.unconsumed_tail), reader.flush(), reader.eof)
attempt(lambda: reader.decompress(b"more", 1))

reader = zlib.decompressobj()
attempt(lambda: reader.decompress(whole[:-1] + b"?"))
attempt(lambda: reader.decompress(b"more"))
attempt(lambda: reader.flush())
print(reader.eof)


def kind_of(error: zlib.error) -> str:
    """The library of the system decides which of the texts for wrong codes it shows."""
    text = str(error)
    return "invalid" if ": invalid" in text else text


def unpack(data: bytes, bits: int, step: int, most: int) -> str:
    reader = zlib.decompressobj(bits)
    total, size = 1, 0
    try:
        for at in range(0, len(data), step):
            part = reader.decompress(data[at:at + step], most)
            total, size = zlib.adler32(part, total), size + len(part)
            while reader.unconsumed_tail:
                part = reader.decompress(reader.unconsumed_tail, most)
                total, size = zlib.adler32(part, total), size + len(part)
        part = reader.flush()
    except zlib.error as error:
        return kind_of(error)
    return f"{size + len(part)} {zlib.adler32(part, total)} {reader.eof} {len(reader.unused_data)}"


# Blocks with codes of their own, with the usual codes, and without any, and distances of all sizes.
RAW = base64.b64decode(
    b"7J1nrqw4EIVnKV4AIzUNTVgOwiAsgZEAy1ucnHPOOec8c8pg7n07eNKcT+rbfbGrfOq47J/dZpqVmUfdq9Ev2qtuVbZxaltt28xq"
    b"mpTXzWQnvajFdf2wKTNtzbCotdWdm6xqdDdpNdht7YZG+bkzWqvJbJsfV0nWG6O0GVzfWqNMNzWjV23v1TyasVWu7Sa8VDc2WtnO"
    b"L2o2Wnm7LZ1qmm6cmtar1Vo9rqs9V1l67YLKc6Q31k4WI4PfhlPbOby4yUVtu2DXOTWNfT+v95MYhSEDR5reDmpu45QFgV7GNCrf"
    b"tFtgldJ+ROZpdpva7DoPh2zMcEuvjNNYM9Rl5taiis2roZ2Hbp0W5VvfrlrmToNHaqnabN0ii81duynfzdEt101eq9EZNTsfhLdO"
    b"294dlYy28YuDGafLvYOA2Wm1NHoMAfN8iEPYaOzqjop29ZJaXlJcKOp0PhgdvAjPH1DY9ftwt1pMsKfpcStCWJhxZ7Dt1eaxi2aG"
    b"MxpVPbD/o+4g/RAlBuDp1sx97LwY2nqzzIs9PBEtLdY7LLUNrDwMOieevp9SgrpYz9nixz7eWzr4MusRZSzNbmZs7uDuaWgsez9L"
    b"R0hULJ0l4TA4JhbJ8pqaO1Gy2N4POHdn5s3e6Y+959x2r2Mkrm0tju8SPDbT5KCnjc0lbSMtOQ1z41cTWlEeRPfP+ve08ewfde79"
    b"F3zdOw7i4spQfy6279s+Jeo8Lov9MCAu5jw266wczSSCpAPP5gtnIgTG/Q+7E7p175R4H9wZGK6wY7qYHrpjv1fmw439iojCwtEU"
    b"z2Iby+fetc167tRxDPfokCt6fSSUHh82vzk33l09sPi8lMJZ2y+8YOP+57ztur1B4m6c/RWExqdnK9mzu1BSdOA0TRyUtffjLpMl"
    b"/XEepBF2E3G1HbvcukGPrg1BE6ztB72ZtnuUEEIIIYQQQgghhBBCCCGEEEIIIYQQQgghhBBCCCGEEEIIIYQQQgghhBBCCCGEEELI"
    b"QwG/CvPh+irMS5ImeVInaZFcb0lWJHmdFHlSpUl6wdgV73mOUcyoMQVzrje8V3WSXXPMRzTm5Tneqzy5XevkVhZJgXkF3kv8X+J5"
    b"hfEa8+pC8iIwvSBDmiJVKjnTK5KnmaySy3I3WbcQAYUoKaEorXLRAIXXi6hIRfH1UifX7JIn1/ySQhkiroV8KuVZJaM15mUSkSG/"
    b"iIbyDPmyHJkzWSMrsVpWYd2shoL8Ai25qMoz6MtzKM0LaM5LqVbKuF1Qzy2VgjOpGCPJTWq+lfKpxrPiglFEpXATEcUNsUWJLEWF"
    b"fOXlJuYgosSaSXnDumUJBWUNLZVYX12hr8plLwporiqor6UOzMAnqISbqLKuUO8jhBBCCCGEEEIIIYQQQgghhBBCCCGE/A/gD+by"
    b"B3Mfsh/MfezxJ5586ulnnn3u+RdefOnlV1597fU33nzr7Xfefe/9Dz786ONPPv3s8y++/Orrb7797vsffvzp519+/e33P/786+9/"
    b"/v0PAAD//0vLrEhNUUjOT0kt1lFIQ3CsFSoqq6prauvqGxqbmlta29o7Oru6e3r7+idMnDR5ytRp02fMnDV7ztx58xcsXLR4ydJl"
    b"y1esXLV6zdp16zds3LSZEr0A"
)
text = zlib.decompress(RAW, -15)
print(len(RAW), len(text), zlib.adler32(text))
packed = {
    -15: RAW,
    15: b"\x78\xda" + RAW + zlib.adler32(text).to_bytes(4, "big"),
    31: b"\x1f\x8b\x08" + bytes(7) + RAW + zlib.crc32(text).to_bytes(4, "little") + len(text).to_bytes(4, "little"),
}
seed = 7
found: dict[str, int] = {}
for bits, data in packed.items():
    for step, most in ((100000, 0), (100000, 777), (100, 0), (1, 0), (11, 1000)):
        print(bits, step, most, unpack(data + b"rest", bits, step, most))
    for turn in range(200):
        seed = seed * 1103515245 + 12345 & 0x7FFFFFFF
        damaged = bytearray(data)
        damaged[(seed >> 8) % (120 if turn % 2 else len(data))] ^= 1 << (seed >> 4 & 7)
        answer = unpack(bytes(damaged), bits, 100000 if turn % 3 else 99, 0)
        answer = answer if answer.startswith(("invalid", "Error")) else f"{turn} {answer}"
        found[answer] = found.get(answer, 0) + 1
    for size in range(0, len(data), 23):
        answer = unpack(data[:size], bits, 100000, 0)
        found[answer] = found.get(answer, 0) + 1
for answer, count in sorted(found.items()):
    print(count, answer)
