"""Bytes don't wait for text that is printed before them, unless somebody flushes that."""

import sys

print("a")
sys.stdout.buffer.write(b"1\n")
print("b", 3)
sys.stdout.buffer.write(b"2\n" * 40000)
print("c", end="")
sys.stdout.buffer.write(bytearray(b"3\n"))
sys.stdout.flush()
print("d")
sys.stdout.flush()
sys.stdout.buffer.write(b"4\n")
print("x" * 8000)
sys.stdout.buffer.write(b"5\n")
sys.stdout.flush()
print("y" * 70000)
sys.stdout.flush()
sys.stdout.buffer.write(b"6\n" * 50000)
print("end")
print(type(sys.stdout.buffer).__name__, sys.stdout.buffer.writable())
sys.stderr.buffer.write(b"")
