"""`bz2` packs runs, repeated parts and large blocks like the C library, and refuses data that is damaged anywhere."""

import binascii
import bz2


def numbers(count: int, seed: int) -> list[int]:
    result: list[int] = []
    for _ in range(count):
        seed = (seed * 1103515245 + 12345) % 2147483648
        result.append(seed >> 16)
    return result


def show(name: str, data: bytes, level: int = 9) -> None:
    packed = bz2.compress(data, level)
    print(name, len(data), len(packed), binascii.crc32(packed), bz2.decompress(packed) == data)


show("nothing", b"")
for size in (1, 2, 3, 4, 5, 254, 255, 256, 258, 259, 260, 1000):
    show("a run", b"a" * size)
show("runs", b"".join([bytes([at % 7]) * (at % 11) for at in range(400)]))
show("all bytes", bytes(range(256)))
show("all bytes backwards", bytes(range(256))[::-1] * 3)

WORDS = ["the", "quick", "brown", "fox", "jumps", "over", "a", "lazy", "dog", "and", "runs", "away"]
for count in (30, 90, 200, 400, 900, 4000):
    show("words", " ".join([WORDS[number % 12] for number in numbers(count, count)]).encode())
for count in (100, 3000, 12000):
    show("any bytes", bytes([number % 256 for number in numbers(count, 5)]))
    show("few bytes", bytes([number % 3 for number in numbers(count, 6)]))

# Many rotations of these are the same for a long time, or for ever.
for part, times in ((2, 6000), (7, 1500), (100, 99), (100, 101), (1000, 9), (1000, 12), (6000, 2), (5000, 3)):
    show("repeated", bytes([number % 50 for number in numbers(part, part)]) * times)
show("a large part twice", bytes([number % 256 for number in numbers(9000, 1)]) * 2 + b"end")

text = " ".join([WORDS[number % 12] + str(number % 40) for number in numbers(24000, 3)]).encode()
show("several blocks", text, 1)
show("one block", text, 2)

packer = bz2.BZ2Compressor(1)
parts = [packer.compress(text[at:at + 7001]) for at in range(0, len(text), 7001)]
print(b"".join(parts) + packer.flush() == bz2.compress(text, 1))


def unpack(data: bytes, step: int, most: int) -> str:
    reader = bz2.BZ2Decompressor()
    checksum, size = 0, 0
    try:
        for at in range(0, len(data), step):
            part = reader.decompress(data[at:at + step], most)
            while True:
                checksum, size = binascii.crc32(part, checksum), size + len(part)
                if reader.eof or reader.needs_input:
                    break
                part = reader.decompress(b"", most)
            if reader.eof:
                break
    except OSError as error:
        return f"{type(error).__name__} {error}"
    return f"{size} {checksum} {reader.eof} {len(reader.unused_data)}"


whole = bz2.compress(text[:3000] + b"z" * 700) + b"more"
for step, most in ((1, -1), (1, 1), (7, 100), (5000, 1), (5000, 0), (5000, 255), (900, 5000)):
    print(step, most, unpack(whole, step, most) if most else bz2.BZ2Decompressor().decompress(whole, 0))
print(unpack(bz2.compress(text, 1), 4000, 30000))

small = bz2.compress(b"a small text with a few letters, and aaaaaaaaaaaaaa")
answers: dict[str, int] = {}
for at in range(len(small)):
    # The first bit after the checksum of a block is for data of very old versions.
    for change in (1, 16, 64) if at == 14 else (1, 16, 128, 255):
        answer = unpack(small[:at] + bytes([small[at] ^ change]) + small[at + 1:], 50, 20)
        answers[answer] = answers.get(answer, 0) + 1
    answer = unpack(small[:at], 9, -1)
    answers[answer] = answers.get(answer, 0) + 1
for answer in sorted(answers):
    print(answers[answer], answer)
wrong = numbers(600, 9)
print([unpack(whole[:at] + bytes([wrong[at % 600] % 256]) + whole[at + 1:], 64, 999) for at in range(0, len(whole), 40)])
