"""Functions of the library get an `int` or a `float`, also inside of a tuple."""

import io
import random
import wave

for seed in range(6):
    random.seed(seed)
    sound = wave.open(io.BytesIO(), "wb")
    rate = random.choice([8000, 8000.0, 9000.5])
    sound.setparams((1, 2, rate, 0, "NONE", "x"))
    print(rate, sound.getframerate())
    sound.setparams((1, 2, random.choice([True, 2.5]), 0, "NONE", "x", 1))
    print(sound.getparams())
