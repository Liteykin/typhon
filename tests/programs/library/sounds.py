"""Sound files: written and read with `wave`, in memory and on disk, whole and damaged."""

import io
import math
import os
import struct
import sys
import tempfile
import wave

n = len(sys.argv)


def tone(rate: int, seconds: float, pitch: float) -> bytes:
    count = int(rate * seconds)
    return b"".join(struct.pack("<h", int(20000 * math.sin(2 * math.pi * pitch * at / rate))) for at in range(count))


with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "tone.wav")
    with wave.open(path, "wb") as sound:
        sound.setnchannels(1)
        sound.setsampwidth(2)
        sound.setframerate(8000)
        sound.writeframes(tone(8000, 0.05 * n, 440.0))
        print(sound.tell(), sound.getnframes(), sound.getframerate())
    with wave.open(path) as sound:
        print(sound.getparams(), sound.getnframes() / sound.getframerate())
        params = sound.getparams()
        first = sound.readframes(10)
        print(struct.unpack("<10h", first), sound.tell())
        rest = sound.readframes(sound.getnframes())
        print(len(rest), sound.readframes(5), sound.tell())
        sound.rewind()
        print(sound.readframes(3) == first[:6])
        sound.setpos(5)
        print(sound.readframes(2) == first[10:14], sound.tell())
        for place in (-1, 401):
            try:
                sound.setpos(place)
            except wave.Error as error:
                print(error)
    louder = os.path.join(folder, "louder.wav")
    with wave.open(louder, "wb") as sound:
        sound.setparams(params)
        data = first + rest
        samples = [int.from_bytes(data[at : at + 2], "little", signed=True) for at in range(0, len(data), 2)]
        for sample in samples:
            sound.writeframesraw(struct.pack("<h", sample // 2))
    print(os.path.getsize(path), os.path.getsize(louder))
    forgotten = os.path.join(folder, "forgotten.wav")

    def forget() -> None:
        sound = wave.open(forgotten, "wb")
        sound.setparams((1, 1, 8000, 0, "NONE", "not compressed"))
        for _ in range(3 * n):
            sound.writeframesraw(b"x")

    forget()
    print(open(forgotten, "rb").read())
    try:
        wave.open(os.path.join(folder, "none.wav"), "rb")
    except FileNotFoundError as error:
        print(type(error).__name__)

out = io.BytesIO()
sound = wave.open(out, "wb")
for step in range(9):
    try:
        match step:
            case 0:
                print(sound.getnchannels())
            case 1:
                print(sound.getsampwidth())
            case 2:
                print(sound.getframerate())
            case 3:
                print(sound.getparams())
            case 4:
                sound.setnchannels(0)
            case 5:
                sound.setsampwidth(5)
            case 6:
                sound.setframerate(0.4)
            case 7:
                sound.setcomptype("ULAW", "u-law")
            case _:
                sound.writeframes(b"ab")
    except wave.Error as error:
        print(step, error)
sound.setnchannels(2)
sound.setsampwidth(3)
sound.setframerate(44100.5)
sound.setnframes(1)
sound.writeframes(b"abcdef" * 2 + b"xyz")
for change in (sound.setnchannels, sound.setsampwidth, sound.setnframes, sound.setformat):
    try:
        change(1)
    except wave.Error as error:
        print(error)
sound.close()
sound.close()
print(out.getvalue())
out = io.BytesIO()
with wave.open(out, "w") as sound:
    sound.setparams((2, 4, 48000, 0, "NONE", "not compressed", wave.WAVE_FORMAT_IEEE_FLOAT))
    sound.writeframes(struct.pack("<4f", 0.5, -0.5, 1.0, -1.0))
    print(sound.getformat())
print(out.getvalue())
whole = out.getvalue()
with wave.open(io.BytesIO(whole)) as sound:
    print(sound.getparams(), sound.getformat(), struct.unpack("<2f", sound.readframes(1)))
for data in (b"", whole[:30], whole[:44], b"RIFX" + whole[4:], whole[:8] + b"AVI " + whole[12:], whole[:20] + b"\x07" + whole[21:]):
    try:
        print(wave.open(io.BytesIO(data), "rb").getparams())
    except (wave.Error, EOFError) as error:
        print(type(error).__name__, error)
