"""What goes wrong with files with bytes, as far as nobody has to run them."""

from pathlib import Path

with open("numbers.bin", "wb") as out:
    out.write("text")
with open("numbers.bin", "rb") as numbers:
    for line in numbers:
        print(line.split(","), line + "\n")
    numbers.seek("a")
open("numbers.bin", 5)
