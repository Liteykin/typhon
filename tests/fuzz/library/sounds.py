"""Reads random sound files, most of them damaged, and writes random ones."""

import io
import random
import sys
import wave

random.seed(int(sys.argv[1]))
PLAIN = b"\x01\x00\x00\x00\x00\x00\x10\x00\x80\x00\x00\xaa\x008\x9bq"


def some(size: int) -> bytes:
    return bytes([random.randrange(256) for _ in range(size)])


def number(value: int, size: int) -> bytes:
    if random.random() < 0.04:
        value = random.choice([0, 1, value + 1, value * 2, 255])
    return (value % 256**size).to_bytes(size, "little")


def part(name: bytes, data: bytes) -> bytes:
    pad = b"\x00" if len(data) % 2 and random.random() < 0.9 else b""
    return name + number(len(data), 4) + data + pad


def file() -> bytes:
    channels, width, rate = random.randrange(1, 4), random.randrange(1, 5), random.choice([8000, 44100])
    kind = random.choice([1, 1, 1, 3, 0xFFFE])
    head = number(kind, 2) + number(channels, 2) + number(rate, 4) + number(rate * channels * width, 4)
    head += number(channels * width, 2) + number(8 * width - random.choice([0, 0, 0, 3]), 2)
    if kind == 0xFFFE:
        head += number(22, 2) + number(8 * width, 2) + number(3, 4) + (PLAIN if random.random() < 0.8 else some(16))
    parts = [part(b"fmt ", head), part(b"data", some(random.randrange(40)))]
    for _ in range(random.choice([0, 0, 1, 2])):
        name = random.choice([b"LIST", b"fact", b"junk", b"fmt "])
        parts.insert(random.randrange(3), part(name, some(random.randrange(9))))
    if random.random() < 0.05:
        random.shuffle(parts)
    body = b"WAVE" + b"".join(parts)
    data = random.choice([b"RIFF"] * 30 + [b"RIFX"]) + number(len(body), 4) + body
    if random.random() < 0.2:
        data = data[: random.randrange(len(data))]
    return data + some(random.choice([0, 0, 5]))


def read(data: bytes) -> None:
    under = io.BytesIO(data)
    try:
        sound = wave.open(under, "rb")
    except (wave.Error, EOFError, RuntimeError) as error:
        print(type(error).__name__, error)
        return
    print(sound.getparams(), sound.getformat())
    for _ in range(6):
        try:
            match random.randrange(5):
                case 0:
                    sound.rewind()
                case 1:
                    sound.setpos(random.randrange(-1, sound.getnframes() + 2) if sound.getnframes() < 99 else 1)
                case 2:
                    print(sound.readframes(-1))
                case _:
                    print(sound.readframes(random.randrange(6)), sound.tell())
        except (wave.Error, RuntimeError) as error:
            print(type(error).__name__, error)


def write() -> None:
    under = io.BytesIO()
    under.write(some(random.choice([0, 0, 3])))
    sound = wave.open(under, "wb")
    try:
        width, channels = random.randrange(1, 6), random.randrange(4)
        kind = random.choice([1, 1, 3])
        sound.setparams((channels, width, random.choice([8000, 11025.5, 0]), random.randrange(4), "NONE", "x", kind))
        for _ in range(random.randrange(4)):
            data = some(random.randrange(9))
            if random.random() < 0.5:
                sound.writeframes(data)
            else:
                sound.writeframesraw(data)
            print(sound.tell(), under.getvalue())
        sound.close()
    except wave.Error as error:
        print(error)
        return
    print(under.getvalue())
    read(under.getvalue())


for _ in range(3000):
    if random.random() < 0.7:
        read(file())
    else:
        write()
